"use client";

import { useConnection, useWallet } from "@solana/wallet-adapter-react";
import { Program, AnchorProvider, BN } from "@coral-xyz/anchor";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  getAssociatedTokenAddress,
  createAssociatedTokenAccountInstruction,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAccount,
} from "@solana/spl-token";
import { useMemo, useCallback } from "react";
import IDL from "../lib/dollar_dream.json";

const PROGRAM_ID = new PublicKey("B4n2YuZaFbyRP6FfZdeH8sW6JwQ2xkPqgTBUJ5AC3NtD");

export interface JackpotState {
  authority: PublicKey;
  usdcMint: PublicKey;
  userPoolVault: PublicKey;
  lpPoolVault: PublicKey;
  feeVault: PublicKey;
  userPoolTotal: BN;
  lpPoolTotal: BN;
  lpFeesTotal: BN;
  referrerFeesTotal: BN;
  ticketPrice: BN;
  lpFeeBps: number;
  referrerFeeBps: number;
  protocolFeeBps: number;
  roundDuration: BN;
  lastJackpotTimestamp: BN;
  currentRound: BN;
  isDrawing: boolean;
  isPaused: boolean;
  maxLpCount: number;
  currentLpCount: number;
  lpPoolCap: BN;
  minLpDeposit: BN;
  vrfAccount: PublicKey;
  pendingRandomness: number[];
  hasPendingRandomness: boolean;
  totalJackpotsPaid: BN;
  totalTicketsSold: BN;
  bump: number;
}

export interface UserInfo {
  user: PublicKey;
  ticketsPurchasedBps: BN;
  lastRoundParticipated: BN;
  winningsClaimable: BN;
  lifetimeTickets: BN;
  lifetimeWinnings: BN;
  isActive: boolean;
  bump: number;
}

export interface LpInfo {
  lp: PublicKey;
  principal: BN;
  stake: BN;
  riskPercentage: number;
  pendingRiskPercentage: number;
  feesClaimable: BN;
  winningsPending: BN;
  depositRound: BN;
  isActive: boolean;
  isWithdrawing: boolean;
  lifetimeFeesEarned: BN;
  lifetimeWinnings: BN;
  bump: number;
}

export const useProgram = () => {
  const { connection } = useConnection();
  const wallet = useWallet();

  const provider = useMemo(() => {
    if (!wallet.publicKey) return null;
    return new AnchorProvider(connection, wallet as any, {
      commitment: "confirmed",
    });
  }, [connection, wallet]);

  const program = useMemo(() => {
    if (!provider) return null;
    return new Program(IDL as any, provider);
  }, [provider]);

  const statePda = useMemo(() => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("jackpot_state")],
      PROGRAM_ID
    );
    return pda;
  }, []);

  const userPoolVault = useMemo(() => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_pool_vault")],
      PROGRAM_ID
    );
    return pda;
  }, []);

  const lpPoolVault = useMemo(() => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("lp_pool_vault")],
      PROGRAM_ID
    );
    return pda;
  }, []);

  const feeVault = useMemo(() => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("fee_vault")],
      PROGRAM_ID
    );
    return pda;
  }, []);

  const getUserInfoPda = useCallback((user: PublicKey) => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_info"), user.toBuffer()],
      PROGRAM_ID
    );
    return pda;
  }, []);

  const getLpInfoPda = useCallback((lp: PublicKey) => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("lp_info"), lp.toBuffer()],
      PROGRAM_ID
    );
    return pda;
  }, []);

  const fetchState = useCallback(async (): Promise<JackpotState | null> => {
    if (!program) return null;
    try {
      const state = await (program.account as any).jackpotState.fetch(statePda);
      return state as JackpotState;
    } catch (e) {
      console.error("Failed to fetch state:", e);
      return null;
    }
  }, [program, statePda]);

  const fetchUserInfo = useCallback(async (user: PublicKey): Promise<UserInfo | null> => {
    if (!program) return null;
    try {
      const userInfoPda = getUserInfoPda(user);
      const userInfo = await (program.account as any).userInfo.fetch(userInfoPda);
      return userInfo as UserInfo;
    } catch (e) {
      return null;
    }
  }, [program, getUserInfoPda]);

  const ensureTokenAccount = useCallback(async (mint: PublicKey, owner: PublicKey) => {
    const ata = await getAssociatedTokenAddress(mint, owner);
    try {
      await getAccount(connection, ata);
      return { ata, instruction: null };
    } catch {
      // Account doesn't exist, create instruction
      const instruction = createAssociatedTokenAccountInstruction(
        owner, // payer
        ata,
        owner,
        mint,
        TOKEN_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );
      return { ata, instruction };
    }
  }, [connection]);

  const purchaseTickets = useCallback(async (amount: number, usdcMint: PublicKey) => {
    if (!program || !wallet.publicKey) throw new Error("Wallet not connected");

    const userInfoPda = getUserInfoPda(wallet.publicKey);
    const { ata: userTokenAccount, instruction: createAtaIx } = await ensureTokenAccount(usdcMint, wallet.publicKey);

    let builder = (program.methods as any)
      .purchaseTickets(new BN(amount))
      .accounts({
        state: statePda,
        user: wallet.publicKey,
        userTokenAccount,
        userInfo: userInfoPda,
        userPoolVault,
        feeVault,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      });

    if (createAtaIx) {
      builder = builder.preInstructions([createAtaIx]);
    }

    const tx = await builder.rpc();
    return tx;
  }, [program, wallet.publicKey, statePda, userPoolVault, feeVault, getUserInfoPda, ensureTokenAccount]);

  const lpDeposit = useCallback(async (amount: number, riskPercentage: number, usdcMint: PublicKey) => {
    if (!program || !wallet.publicKey) throw new Error("Wallet not connected");

    const lpInfoPda = getLpInfoPda(wallet.publicKey);
    const { ata: lpTokenAccount, instruction: createAtaIx } = await ensureTokenAccount(usdcMint, wallet.publicKey);

    let builder = (program.methods as any)
      .lpDeposit(new BN(amount), riskPercentage)
      .accounts({
        state: statePda,
        lp: wallet.publicKey,
        lpTokenAccount,
        lpInfo: lpInfoPda,
        lpPoolVault,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      });

    if (createAtaIx) {
      builder = builder.preInstructions([createAtaIx]);
    }

    const tx = await builder.rpc();
    return tx;
  }, [program, wallet.publicKey, statePda, lpPoolVault, getLpInfoPda, ensureTokenAccount]);

  const fetchLpInfo = useCallback(async (lp: PublicKey): Promise<LpInfo | null> => {
    if (!program) return null;
    try {
      const lpInfoPda = getLpInfoPda(lp);
      const lpInfo = await (program.account as any).lpInfo.fetch(lpInfoPda);
      return lpInfo as LpInfo;
    } catch (e) {
      return null;
    }
  }, [program, getLpInfoPda]);

  const lpWithdraw = useCallback(async (amount: number, usdcMint: PublicKey) => {
    if (!program || !wallet.publicKey) throw new Error("Wallet not connected");

    const lpInfoPda = getLpInfoPda(wallet.publicKey);
    const lpTokenAccount = await getAssociatedTokenAddress(usdcMint, wallet.publicKey);

    const tx = await (program.methods as any)
      .lpWithdraw(new BN(amount))
      .accounts({
        state: statePda,
        lp: wallet.publicKey,
        lpTokenAccount,
        lpInfo: lpInfoPda,
        lpPoolVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    return tx;
  }, [program, wallet.publicKey, statePda, lpPoolVault, getLpInfoPda]);

  const lpClaimFees = useCallback(async (usdcMint: PublicKey) => {
    if (!program || !wallet.publicKey) throw new Error("Wallet not connected");

    const lpInfoPda = getLpInfoPda(wallet.publicKey);
    const lpTokenAccount = await getAssociatedTokenAddress(usdcMint, wallet.publicKey);

    const tx = await (program.methods as any)
      .lpClaimFees()
      .accounts({
        state: statePda,
        lp: wallet.publicKey,
        lpTokenAccount,
        lpInfo: lpInfoPda,
        feeVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    return tx;
  }, [program, wallet.publicKey, statePda, feeVault, getLpInfoPda]);

  return {
    program,
    provider,
    statePda,
    userPoolVault,
    lpPoolVault,
    feeVault,
    getUserInfoPda,
    getLpInfoPda,
    fetchState,
    fetchUserInfo,
    fetchLpInfo,
    purchaseTickets,
    lpDeposit,
    lpWithdraw,
    lpClaimFees,
    connected: wallet.connected,
    publicKey: wallet.publicKey,
  };
};
