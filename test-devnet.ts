import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DollarDream } from "./target/types/dollar_dream";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

async function main() {
  // Connect to devnet
  const connection = new anchor.web3.Connection("https://api.devnet.solana.com", "confirmed");

  // Load wallet from default location
  const walletKeypair = anchor.web3.Keypair.fromSecretKey(
    Uint8Array.from(require("/Users/godindisguise/.config/solana/id.json"))
  );

  const wallet = new anchor.Wallet(walletKeypair);
  const provider = new anchor.AnchorProvider(connection, wallet, { commitment: "confirmed" });
  anchor.setProvider(provider);

  const program = anchor.workspace.DollarDream as Program<DollarDream>;

  console.log("Wallet:", wallet.publicKey.toString());
  console.log("Program ID:", program.programId.toString());

  const balance = await connection.getBalance(wallet.publicKey);
  console.log("Balance:", balance / anchor.web3.LAMPORTS_PER_SOL, "SOL");

  // Derive PDAs
  const [statePda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("jackpot_state")],
    program.programId
  );
  const [userPoolVault] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("user_pool_vault")],
    program.programId
  );
  const [lpPoolVault] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("lp_pool_vault")],
    program.programId
  );
  const [feeVault] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("fee_vault")],
    program.programId
  );

  console.log("\nPDAs:");
  console.log("State PDA:", statePda.toString());
  console.log("User Pool Vault:", userPoolVault.toString());
  console.log("LP Pool Vault:", lpPoolVault.toString());
  console.log("Fee Vault:", feeVault.toString());

  // Check if already initialized
  try {
    const existingState = await program.account.jackpotState.fetch(statePda);
    console.log("\n--- Protocol already initialized! ---");
    console.log("Authority:", existingState.authority.toString());
    console.log("Ticket Price:", existingState.ticketPrice.toString(), "lamports");
    console.log("Current Round:", existingState.currentRound.toString());
    console.log("Is Paused:", existingState.isPaused);
    console.log("User Pool Total:", existingState.userPoolTotal.toString());
    console.log("LP Pool Total:", existingState.lpPoolTotal.toString());
    return;
  } catch (e) {
    console.log("\nProtocol not yet initialized. Initializing...");
  }

  // Create a test USDC mint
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
      ticketPrice: new anchor.BN(1_000_000), // 1 USDC
      lpFeeBps: 2000, // 20%
      referrerFeeBps: 1000, // 10%
      protocolFeeBps: 0,
      roundDuration: new anchor.BN(86400), // 24 hours
      maxLpCount: 100,
      lpPoolCap: new anchor.BN(1000000_000_000), // 1M USDC
      minLpDeposit: new anchor.BN(250_000_000), // 250 USDC
    })
    .accounts({
      authority: wallet.publicKey,
      state: statePda,
      usdcMint: usdcMint,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();
  console.log("State initialized! Tx:", tx1);

  // Step 2: Initialize User Vault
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
  console.log("User vault initialized! Tx:", tx2);

  // Step 3: Initialize LP Vault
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
  console.log("LP vault initialized! Tx:", tx3);

  // Step 4: Initialize Fee Vault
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
  console.log("Fee vault initialized! Tx:", tx4);

  // Verify
  console.log("\n--- Verifying initialization ---");
  const state = await program.account.jackpotState.fetch(statePda);
  console.log("Authority:", state.authority.toString());
  console.log("USDC Mint:", state.usdcMint.toString());
  console.log("User Pool Vault:", state.userPoolVault.toString());
  console.log("LP Pool Vault:", state.lpPoolVault.toString());
  console.log("Fee Vault:", state.feeVault.toString());
  console.log("Ticket Price:", state.ticketPrice.toString());
  console.log("Current Round:", state.currentRound.toString());

  console.log("\n=== SUCCESS! Protocol initialized on devnet ===");
}

main().catch(console.error);
