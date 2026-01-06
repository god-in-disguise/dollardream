import * as anchor from "@coral-xyz/anchor";
import { createMint, TOKEN_PROGRAM_ID } from "@solana/spl-token";
import BN from "bn.js";
import fs from "fs";

const IDL = JSON.parse(fs.readFileSync("./target/idl/dollar_dream.json", "utf8"));

async function main() {
  const connection = new anchor.web3.Connection("https://api.devnet.solana.com", "confirmed");

  const secretKey = JSON.parse(fs.readFileSync("/Users/godindisguise/.config/solana/id.json", "utf8"));
  const walletKeypair = anchor.web3.Keypair.fromSecretKey(Uint8Array.from(secretKey));
  const wallet = new anchor.Wallet(walletKeypair);
  const provider = new anchor.AnchorProvider(connection, wallet, { commitment: "confirmed" });

  const programId = new anchor.web3.PublicKey("B4n2YuZaFbyRP6FfZdeH8sW6JwQ2xkPqgTBUJ5AC3NtD");
  const program = new anchor.Program(IDL, provider);

  console.log("Wallet:", wallet.publicKey.toString());
  console.log("Program ID:", programId.toString());

  const balance = await connection.getBalance(wallet.publicKey);
  console.log("Balance:", balance / anchor.web3.LAMPORTS_PER_SOL, "SOL");

  // Derive PDAs
  const [statePda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("jackpot_state")],
    programId
  );
  const [userPoolVault] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("user_pool_vault")],
    programId
  );
  const [lpPoolVault] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("lp_pool_vault")],
    programId
  );
  const [feeVault] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("fee_vault")],
    programId
  );

  console.log("\nPDAs:");
  console.log("State PDA:", statePda.toString());

  // Check if already initialized
  try {
    const existingState = await program.account.jackpotState.fetch(statePda);
    console.log("\n=== Protocol already initialized! ===");
    console.log("Authority:", existingState.authority.toString());
    console.log("USDC Mint:", existingState.usdcMint.toString());
    console.log("Ticket Price:", existingState.ticketPrice.toString(), "lamports (", Number(existingState.ticketPrice) / 1_000_000, "USDC)");
    console.log("Current Round:", existingState.currentRound.toString());
    console.log("Is Paused:", existingState.isPaused);
    console.log("Is Drawing:", existingState.isDrawing);
    console.log("User Pool Total:", existingState.userPoolTotal.toString());
    console.log("LP Pool Total:", existingState.lpPoolTotal.toString());
    console.log("LP Fee BPS:", existingState.lpFeeBps, "(", existingState.lpFeeBps / 100, "%)");
    console.log("Referrer Fee BPS:", existingState.referrerFeeBps, "(", existingState.referrerFeeBps / 100, "%)");
    console.log("\nThe contract is working on devnet!");
    return;
  } catch (e) {
    console.log("\nProtocol not yet initialized. Initializing now...");
  }

  // Create test USDC mint
  console.log("\nCreating test USDC mint...");
  const usdcMint = await createMint(
    connection,
    walletKeypair,
    wallet.publicKey,
    null,
    6
  );
  console.log("USDC Mint:", usdcMint.toString());

  // Step 1: Initialize State
  console.log("\nStep 1: Initializing state...");
  const tx1 = await program.methods
    .initializeState({
      ticketPrice: new BN(1_000_000),
      lpFeeBps: 2000,
      referrerFeeBps: 1000,
      protocolFeeBps: 0,
      roundDuration: new BN(86400),
      maxLpCount: 100,
      lpPoolCap: new BN(1000000_000_000),
      minLpDeposit: new BN(250_000_000),
    })
    .accounts({
      authority: wallet.publicKey,
      state: statePda,
      usdcMint: usdcMint,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();
  console.log("Tx:", tx1);

  // Step 2
  console.log("\nStep 2: Initializing user pool vault...");
  const tx2 = await program.methods
    .initializeUserVault()
    .accounts({
      authority: wallet.publicKey,
      state: statePda,
      usdcMint: usdcMint,
      userPoolVault: userPoolVault,
      tokenProgram: TOKEN_PROGRAM_ID,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();
  console.log("Tx:", tx2);

  // Step 3
  console.log("\nStep 3: Initializing LP pool vault...");
  const tx3 = await program.methods
    .initializeLpVault()
    .accounts({
      authority: wallet.publicKey,
      state: statePda,
      usdcMint: usdcMint,
      lpPoolVault: lpPoolVault,
      tokenProgram: TOKEN_PROGRAM_ID,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();
  console.log("Tx:", tx3);

  // Step 4
  console.log("\nStep 4: Initializing fee vault...");
  const tx4 = await program.methods
    .initializeFeeVault()
    .accounts({
      authority: wallet.publicKey,
      state: statePda,
      usdcMint: usdcMint,
      feeVault: feeVault,
      tokenProgram: TOKEN_PROGRAM_ID,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();
  console.log("Tx:", tx4);

  // Verify
  console.log("\n=== Verifying ===");
  const state = await program.account.jackpotState.fetch(statePda);
  console.log("Authority:", state.authority.toString());
  console.log("USDC Mint:", state.usdcMint.toString());
  console.log("Ticket Price:", state.ticketPrice.toString());
  console.log("Current Round:", state.currentRound.toString());

  console.log("\n=== SUCCESS! Protocol initialized on devnet ===");
}

main().catch(console.error);
