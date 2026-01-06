import * as anchor from "@coral-xyz/anchor";
import { Program, AnchorProvider, BN } from "@coral-xyz/anchor";
import {
  PublicKey,
  Keypair,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  Connection,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  getAssociatedTokenAddress,
  createAssociatedTokenAccountInstruction,
} from "@solana/spl-token";

// Import IDL (generated after build)
// import { DollarDream, IDL } from "../target/types/dollar_dream";

export const PROGRAM_ID = new PublicKey("DDream111111111111111111111111111111111111111");

// Seeds for PDAs
export const SEEDS = {
  STATE: Buffer.from("jackpot_state"),
  USER_POOL_VAULT: Buffer.from("user_pool_vault"),
  LP_POOL_VAULT: Buffer.from("lp_pool_vault"),
  FEE_VAULT: Buffer.from("fee_vault"),
  USER_INFO: Buffer.from("user_info"),
  LP_INFO: Buffer.from("lp_info"),
  REFERRER_INFO: Buffer.from("referrer_info"),
  ROUND_HISTORY: Buffer.from("round_history"),
};

export interface InitializeParams {
  ticketPrice: BN;
  lpFeeBps: number;
  referrerFeeBps: number;
  protocolFeeBps: number;
  roundDuration: BN;
  maxLpCount: number;
  lpPoolCap: BN;
  minLpDeposit: BN;
}

export interface UpdateConfigParams {
  ticketPrice?: BN;
  lpFeeBps?: number;
  referrerFeeBps?: number;
  protocolFeeBps?: number;
  roundDuration?: BN;
  maxLpCount?: number;
  lpPoolCap?: BN;
  minLpDeposit?: BN;
}

export class DollarDreamSDK {
  private program: any; // Program<DollarDream>;
  private provider: AnchorProvider;
  private usdcMint: PublicKey;

  // PDAs
  public statePda: PublicKey;
  public userPoolVault: PublicKey;
  public lpPoolVault: PublicKey;
  public feeVault: PublicKey;

  constructor(
    provider: AnchorProvider,
    usdcMint: PublicKey,
    programId: PublicKey = PROGRAM_ID
  ) {
    this.provider = provider;
    this.usdcMint = usdcMint;
    // this.program = new Program(IDL, programId, provider);

    // Derive PDAs
    [this.statePda] = PublicKey.findProgramAddressSync(
      [SEEDS.STATE],
      programId
    );

    [this.userPoolVault] = PublicKey.findProgramAddressSync(
      [SEEDS.USER_POOL_VAULT],
      programId
    );

    [this.lpPoolVault] = PublicKey.findProgramAddressSync(
      [SEEDS.LP_POOL_VAULT],
      programId
    );

    [this.feeVault] = PublicKey.findProgramAddressSync(
      [SEEDS.FEE_VAULT],
      programId
    );
  }

  // Helper to get user info PDA
  getUserInfoPda(user: PublicKey): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [SEEDS.USER_INFO, user.toBuffer()],
      PROGRAM_ID
    );
  }

  // Helper to get LP info PDA
  getLpInfoPda(lp: PublicKey): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [SEEDS.LP_INFO, lp.toBuffer()],
      PROGRAM_ID
    );
  }

  // Helper to get referrer info PDA
  getReferrerInfoPda(referrer: PublicKey): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [SEEDS.REFERRER_INFO, referrer.toBuffer()],
      PROGRAM_ID
    );
  }

  // Initialize protocol
  async initialize(
    authority: Keypair,
    params: InitializeParams
  ): Promise<string> {
    const tx = await this.program.methods
      .initialize(params)
      .accounts({
        authority: authority.publicKey,
        state: this.statePda,
        usdcMint: this.usdcMint,
        userPoolVault: this.userPoolVault,
        lpPoolVault: this.lpPoolVault,
        feeVault: this.feeVault,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .signers([authority])
      .rpc();

    return tx;
  }

  // Purchase tickets
  async purchaseTickets(
    user: Keypair,
    amount: BN,
    referrer?: PublicKey
  ): Promise<string> {
    const [userInfoPda] = this.getUserInfoPda(user.publicKey);
    const userTokenAccount = await getAssociatedTokenAddress(
      this.usdcMint,
      user.publicKey
    );

    let referrerInfo = null;
    if (referrer) {
      [referrerInfo] = this.getReferrerInfoPda(referrer);
    }

    const tx = await this.program.methods
      .purchaseTickets(amount)
      .accounts({
        state: this.statePda,
        user: user.publicKey,
        userTokenAccount,
        userInfo: userInfoPda,
        userPoolVault: this.userPoolVault,
        feeVault: this.feeVault,
        referrerInfo,
        referrer: referrer || null,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    return tx;
  }

  // LP deposit
  async lpDeposit(
    lp: Keypair,
    amount: BN,
    riskPercentage: number
  ): Promise<string> {
    const [lpInfoPda] = this.getLpInfoPda(lp.publicKey);
    const lpTokenAccount = await getAssociatedTokenAddress(
      this.usdcMint,
      lp.publicKey
    );

    const tx = await this.program.methods
      .lpDeposit(amount, riskPercentage)
      .accounts({
        state: this.statePda,
        lp: lp.publicKey,
        lpTokenAccount,
        lpInfo: lpInfoPda,
        lpPoolVault: this.lpPoolVault,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([lp])
      .rpc();

    return tx;
  }

  // LP adjust risk
  async lpAdjustRisk(lp: Keypair, newRiskPercentage: number): Promise<string> {
    const [lpInfoPda] = this.getLpInfoPda(lp.publicKey);

    const tx = await this.program.methods
      .lpAdjustRisk(newRiskPercentage)
      .accounts({
        state: this.statePda,
        lp: lp.publicKey,
        lpInfo: lpInfoPda,
      })
      .signers([lp])
      .rpc();

    return tx;
  }

  // LP withdraw (2-step)
  async lpWithdraw(lp: Keypair): Promise<string> {
    const [lpInfoPda] = this.getLpInfoPda(lp.publicKey);
    const lpTokenAccount = await getAssociatedTokenAddress(
      this.usdcMint,
      lp.publicKey
    );

    const tx = await this.program.methods
      .lpWithdraw()
      .accounts({
        state: this.statePda,
        lp: lp.publicKey,
        lpInfo: lpInfoPda,
        lpTokenAccount,
        lpPoolVault: this.lpPoolVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([lp])
      .rpc();

    return tx;
  }

  // Claim winnings
  async claimWinnings(user: Keypair): Promise<string> {
    const [userInfoPda] = this.getUserInfoPda(user.publicKey);
    const userTokenAccount = await getAssociatedTokenAddress(
      this.usdcMint,
      user.publicKey
    );

    const tx = await this.program.methods
      .claimWinnings()
      .accounts({
        state: this.statePda,
        user: user.publicKey,
        userInfo: userInfoPda,
        userTokenAccount,
        userPoolVault: this.userPoolVault,
        lpPoolVault: this.lpPoolVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([user])
      .rpc();

    return tx;
  }

  // Claim LP fees
  async claimLpFees(lp: Keypair): Promise<string> {
    const [lpInfoPda] = this.getLpInfoPda(lp.publicKey);
    const lpTokenAccount = await getAssociatedTokenAddress(
      this.usdcMint,
      lp.publicKey
    );

    const tx = await this.program.methods
      .claimLpFees()
      .accounts({
        state: this.statePda,
        lp: lp.publicKey,
        lpInfo: lpInfoPda,
        lpTokenAccount,
        feeVault: this.feeVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([lp])
      .rpc();

    return tx;
  }

  // Register as referrer
  async registerReferrer(referrer: Keypair): Promise<string> {
    const [referrerInfoPda] = this.getReferrerInfoPda(referrer.publicKey);

    const tx = await this.program.methods
      .registerReferrer()
      .accounts({
        referrer: referrer.publicKey,
        referrerInfo: referrerInfoPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([referrer])
      .rpc();

    return tx;
  }

  // Claim referrer fees
  async claimReferrerFees(referrer: Keypair): Promise<string> {
    const [referrerInfoPda] = this.getReferrerInfoPda(referrer.publicKey);
    const referrerTokenAccount = await getAssociatedTokenAddress(
      this.usdcMint,
      referrer.publicKey
    );

    const tx = await this.program.methods
      .claimReferrerFees()
      .accounts({
        state: this.statePda,
        referrer: referrer.publicKey,
        referrerInfo: referrerInfoPda,
        referrerTokenAccount,
        feeVault: this.feeVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([referrer])
      .rpc();

    return tx;
  }

  // Fetch state
  async getState(): Promise<any> {
    return await this.program.account.jackpotState.fetch(this.statePda);
  }

  // Fetch user info
  async getUserInfo(user: PublicKey): Promise<any> {
    const [userInfoPda] = this.getUserInfoPda(user);
    return await this.program.account.userInfo.fetch(userInfoPda);
  }

  // Fetch LP info
  async getLpInfo(lp: PublicKey): Promise<any> {
    const [lpInfoPda] = this.getLpInfoPda(lp);
    return await this.program.account.lpInfo.fetch(lpInfoPda);
  }

  // Calculate win probability for a user
  async calculateWinProbability(user: PublicKey): Promise<number> {
    const state = await this.getState();
    const userInfo = await this.getUserInfo(user);

    const userTickets = userInfo.ticketsPurchasedBps.toNumber();
    const totalUserTickets =
      (state.userPoolTotal.toNumber() / state.ticketPrice.toNumber()) * 10000;
    const lpTickets =
      (state.lpPoolTotal.toNumber() / state.ticketPrice.toNumber()) * 10000;

    const totalTickets = Math.max(totalUserTickets, lpTickets);

    if (totalTickets === 0) return 0;

    return userTickets / totalTickets;
  }
}

export default DollarDreamSDK;
