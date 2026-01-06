import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DollarDream } from "../target/types/dollar_dream";
import {
  createMint,
  createAccount,
  mintTo,
  getAccount,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { expect } from "chai";

describe("dollar_dream", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.DollarDream as Program<DollarDream>;

  // Test accounts
  let usdcMint: anchor.web3.PublicKey;
  let authority: anchor.web3.Keypair;
  let user1: anchor.web3.Keypair;
  let user2: anchor.web3.Keypair;
  let lp1: anchor.web3.Keypair;
  let referrer: anchor.web3.Keypair;

  // Token accounts
  let user1TokenAccount: anchor.web3.PublicKey;
  let user2TokenAccount: anchor.web3.PublicKey;
  let lp1TokenAccount: anchor.web3.PublicKey;
  let referrerTokenAccount: anchor.web3.PublicKey;

  // PDAs
  let statePda: anchor.web3.PublicKey;
  let userPoolVault: anchor.web3.PublicKey;
  let lpPoolVault: anchor.web3.PublicKey;
  let feeVault: anchor.web3.PublicKey;

  // Constants
  const TICKET_PRICE = new anchor.BN(1_000_000); // 1 USDC
  const LP_FEE_BPS = 2000; // 20%
  const REFERRER_FEE_BPS = 1000; // 10%
  const ROUND_DURATION = new anchor.BN(86400); // 24 hours

  before(async () => {
    // Generate keypairs
    authority = anchor.web3.Keypair.generate();
    user1 = anchor.web3.Keypair.generate();
    user2 = anchor.web3.Keypair.generate();
    lp1 = anchor.web3.Keypair.generate();
    referrer = anchor.web3.Keypair.generate();

    // Airdrop SOL to all accounts
    const airdropAmount = 10 * anchor.web3.LAMPORTS_PER_SOL;
    await Promise.all([
      provider.connection.requestAirdrop(authority.publicKey, airdropAmount),
      provider.connection.requestAirdrop(user1.publicKey, airdropAmount),
      provider.connection.requestAirdrop(user2.publicKey, airdropAmount),
      provider.connection.requestAirdrop(lp1.publicKey, airdropAmount),
      provider.connection.requestAirdrop(referrer.publicKey, airdropAmount),
    ]);

    // Wait for airdrops to confirm
    await new Promise((resolve) => setTimeout(resolve, 2000));

    // Create USDC mint
    usdcMint = await createMint(
      provider.connection,
      authority,
      authority.publicKey,
      null,
      6 // 6 decimals like real USDC
    );

    // Create token accounts
    user1TokenAccount = await createAccount(
      provider.connection,
      user1,
      usdcMint,
      user1.publicKey
    );

    user2TokenAccount = await createAccount(
      provider.connection,
      user2,
      usdcMint,
      user2.publicKey
    );

    lp1TokenAccount = await createAccount(
      provider.connection,
      lp1,
      usdcMint,
      lp1.publicKey
    );

    referrerTokenAccount = await createAccount(
      provider.connection,
      referrer,
      usdcMint,
      referrer.publicKey
    );

    // Mint USDC to users and LP
    const mintAmount = 10000_000_000; // 10,000 USDC

    await mintTo(
      provider.connection,
      authority,
      usdcMint,
      user1TokenAccount,
      authority,
      mintAmount
    );

    await mintTo(
      provider.connection,
      authority,
      usdcMint,
      user2TokenAccount,
      authority,
      mintAmount
    );

    await mintTo(
      provider.connection,
      authority,
      usdcMint,
      lp1TokenAccount,
      authority,
      mintAmount
    );

    // Derive PDAs
    [statePda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("jackpot_state")],
      program.programId
    );

    [userPoolVault] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("user_pool_vault")],
      program.programId
    );

    [lpPoolVault] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("lp_pool_vault")],
      program.programId
    );

    [feeVault] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("fee_vault")],
      program.programId
    );
  });

  describe("Initialize", () => {
    it("initializes the protocol state (Step 1)", async () => {
      const tx = await program.methods
        .initializeState({
          ticketPrice: TICKET_PRICE,
          lpFeeBps: LP_FEE_BPS,
          referrerFeeBps: REFERRER_FEE_BPS,
          protocolFeeBps: 0,
          roundDuration: ROUND_DURATION,
          maxLpCount: 100,
          lpPoolCap: new anchor.BN(1000000_000_000), // 1M USDC
          minLpDeposit: new anchor.BN(250_000_000), // 250 USDC
        })
        .accounts({
          authority: authority.publicKey,
          state: statePda,
          usdcMint: usdcMint,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([authority])
        .rpc();

      console.log("Initialize state tx:", tx);

      // Verify state
      const state = await program.account.jackpotState.fetch(statePda);
      expect(state.authority.toString()).to.equal(authority.publicKey.toString());
      expect(state.ticketPrice.toString()).to.equal(TICKET_PRICE.toString());
      expect(state.currentRound.toString()).to.equal("1");
      expect(state.isPaused).to.be.false;
      expect(state.isDrawing).to.be.false;
    });

    it("initializes user pool vault (Step 2)", async () => {
      const tx = await program.methods
        .initializeUserVault()
        .accounts({
          authority: authority.publicKey,
          state: statePda,
          usdcMint: usdcMint,
          userPoolVault: userPoolVault,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([authority])
        .rpc();

      console.log("Initialize user vault tx:", tx);
    });

    it("initializes LP pool vault (Step 3)", async () => {
      const tx = await program.methods
        .initializeLpVault()
        .accounts({
          authority: authority.publicKey,
          state: statePda,
          usdcMint: usdcMint,
          lpPoolVault: lpPoolVault,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([authority])
        .rpc();

      console.log("Initialize LP vault tx:", tx);
    });

    it("initializes fee vault (Step 4)", async () => {
      const tx = await program.methods
        .initializeFeeVault()
        .accounts({
          authority: authority.publicKey,
          state: statePda,
          usdcMint: usdcMint,
          feeVault: feeVault,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([authority])
        .rpc();

      console.log("Initialize fee vault tx:", tx);

      // Verify all vaults are set
      const state = await program.account.jackpotState.fetch(statePda);
      expect(state.userPoolVault.toString()).to.equal(userPoolVault.toString());
      expect(state.lpPoolVault.toString()).to.equal(lpPoolVault.toString());
      expect(state.feeVault.toString()).to.equal(feeVault.toString());
    });
  });

  describe("LP Operations", () => {
    it("allows LP to deposit", async () => {
      const [lpInfoPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("lp_info"), lp1.publicKey.toBuffer()],
        program.programId
      );

      const depositAmount = new anchor.BN(1000_000_000); // 1000 USDC
      const riskPercentage = 50;

      const tx = await program.methods
        .lpDeposit(depositAmount, riskPercentage)
        .accounts({
          state: statePda,
          lp: lp1.publicKey,
          lpTokenAccount: lp1TokenAccount,
          lpInfo: lpInfoPda,
          lpPoolVault: lpPoolVault,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([lp1])
        .rpc();

      console.log("LP Deposit tx:", tx);

      // Verify LP info
      const lpInfo = await program.account.lpInfo.fetch(lpInfoPda);
      expect(lpInfo.principal.toString()).to.equal(depositAmount.toString());
      expect(lpInfo.riskPercentage).to.equal(riskPercentage);
      expect(lpInfo.isActive).to.be.true;

      // Verify state
      const state = await program.account.jackpotState.fetch(statePda);
      expect(state.currentLpCount).to.equal(1);
    });
  });

  describe("Ticket Purchase", () => {
    it("allows users to purchase tickets", async () => {
      const [userInfoPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("user_info"), user1.publicKey.toBuffer()],
        program.programId
      );

      const purchaseAmount = new anchor.BN(10_000_000); // 10 USDC = 10 tickets

      const tx = await program.methods
        .purchaseTickets(purchaseAmount)
        .accounts({
          state: statePda,
          user: user1.publicKey,
          userTokenAccount: user1TokenAccount,
          userInfo: userInfoPda,
          userPoolVault: userPoolVault,
          feeVault: feeVault,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user1])
        .rpc();

      console.log("Purchase tickets tx:", tx);

      // Verify user info
      const userInfo = await program.account.userInfo.fetch(userInfoPda);
      expect(userInfo.isActive).to.be.true;
      expect(Number(userInfo.ticketsPurchasedBps)).to.be.greaterThan(0);

      // Verify state
      const state = await program.account.jackpotState.fetch(statePda);
      expect(Number(state.userPoolTotal)).to.be.greaterThan(0);
      expect(Number(state.lpFeesTotal)).to.be.greaterThan(0);
    });

    it("allows purchase with referrer", async () => {
      // First register the referrer
      const [referrerInfoPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("referrer_info"), referrer.publicKey.toBuffer()],
        program.programId
      );

      await program.methods
        .registerReferrer()
        .accounts({
          referrer: referrer.publicKey,
          referrerInfo: referrerInfoPda,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([referrer])
        .rpc();

      // Now purchase with referrer
      const [userInfoPda] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("user_info"), user2.publicKey.toBuffer()],
        program.programId
      );

      const purchaseAmount = new anchor.BN(5_000_000); // 5 USDC

      const tx = await program.methods
        .purchaseTicketsWithReferrer(purchaseAmount)
        .accounts({
          state: statePda,
          user: user2.publicKey,
          userTokenAccount: user2TokenAccount,
          userInfo: userInfoPda,
          userPoolVault: userPoolVault,
          feeVault: feeVault,
          referrerInfo: referrerInfoPda,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([user2])
        .rpc();

      console.log("Purchase with referrer tx:", tx);

      // Verify referrer earned fees
      const referrerInfo = await program.account.referrerInfo.fetch(referrerInfoPda);
      expect(Number(referrerInfo.feesClaimable)).to.be.greaterThan(0);
    });
  });

  describe("Admin Operations", () => {
    it("allows admin to pause protocol", async () => {
      await program.methods
        .pause()
        .accounts({
          state: statePda,
          authority: authority.publicKey,
        })
        .signers([authority])
        .rpc();

      const state = await program.account.jackpotState.fetch(statePda);
      expect(state.isPaused).to.be.true;
    });

    it("allows admin to unpause protocol", async () => {
      await program.methods
        .unpause()
        .accounts({
          state: statePda,
          authority: authority.publicKey,
        })
        .signers([authority])
        .rpc();

      const state = await program.account.jackpotState.fetch(statePda);
      expect(state.isPaused).to.be.false;
    });

    it("allows admin to update config", async () => {
      const newTicketPrice = new anchor.BN(2_000_000); // 2 USDC

      await program.methods
        .updateConfig({
          ticketPrice: newTicketPrice,
          lpFeeBps: null,
          referrerFeeBps: null,
          protocolFeeBps: null,
          roundDuration: null,
          maxLpCount: null,
          lpPoolCap: null,
          minLpDeposit: null,
        })
        .accounts({
          state: statePda,
          authority: authority.publicKey,
        })
        .signers([authority])
        .rpc();

      const state = await program.account.jackpotState.fetch(statePda);
      expect(state.ticketPrice.toString()).to.equal(newTicketPrice.toString());
    });
  });
});
