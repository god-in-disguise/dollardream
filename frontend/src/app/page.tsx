"use client";

import { useEffect, useState } from "react";
import { useWallet } from "@solana/wallet-adapter-react";
import dynamic from "next/dynamic";
import Link from "next/link";
import { AsciiDollar, DollarRain } from "../components/AsciiDollar";
import { useProgram, JackpotState, UserInfo } from "../hooks/useProgram";
import { BN } from "@coral-xyz/anchor";

const WalletMultiButton = dynamic(
  () => import("@solana/wallet-adapter-react-ui").then((mod) => mod.WalletMultiButton),
  { ssr: false }
);

function formatUsdc(lamports: BN | number | undefined | null): string {
  if (lamports === undefined || lamports === null) return "0.00";
  const value = typeof lamports === "number"
    ? lamports
    : (lamports.toNumber?.() ?? Number(lamports) ?? 0);
  return (value / 1_000_000).toLocaleString(undefined, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
}

function formatTimeRemaining(lastTimestamp: BN | number | undefined, duration: BN | number | undefined): string {
  if (!lastTimestamp || !duration) return "--:--:--";
  const now = Math.floor(Date.now() / 1000);
  const lastTs = typeof lastTimestamp === "number" ? lastTimestamp : (lastTimestamp.toNumber?.() ?? Number(lastTimestamp));
  const dur = typeof duration === "number" ? duration : (duration.toNumber?.() ?? Number(duration));
  const endTime = lastTs + dur;
  const remaining = endTime - now;

  if (remaining <= 0) return "DRAWING NOW!";

  const hours = Math.floor(remaining / 3600);
  const minutes = Math.floor((remaining % 3600) / 60);
  const seconds = remaining % 60;

  return `${hours.toString().padStart(2, "0")}:${minutes
    .toString()
    .padStart(2, "0")}:${seconds.toString().padStart(2, "0")}`;
}

export default function Home() {
  const wallet = useWallet();
  const { fetchState, fetchUserInfo, purchaseTickets, connected, publicKey } = useProgram();
  const [state, setState] = useState<JackpotState | null>(null);
  const [userInfo, setUserInfo] = useState<UserInfo | null>(null);
  const [ticketCount, setTicketCount] = useState(1);
  const [loading, setLoading] = useState(false);
  const [timeRemaining, setTimeRemaining] = useState("--:--:--");

  // Fetch state on load
  useEffect(() => {
    const load = async () => {
      const s = await fetchState();
      setState(s);
    };
    load();
    const interval = setInterval(load, 10000);
    return () => clearInterval(interval);
  }, [fetchState]);

  // Fetch user info when connected
  useEffect(() => {
    const load = async () => {
      if (publicKey) {
        const ui = await fetchUserInfo(publicKey);
        setUserInfo(ui);
      }
    };
    load();
  }, [publicKey, fetchUserInfo]);

  // Update countdown timer
  useEffect(() => {
    if (!state) return;
    const interval = setInterval(() => {
      setTimeRemaining(formatTimeRemaining(state.lastJackpotTimestamp, state.roundDuration));
    }, 1000);
    return () => clearInterval(interval);
  }, [state]);

  const handlePurchase = async () => {
    if (!state) return;
    setLoading(true);
    try {
      const amount = ticketCount * state.ticketPrice.toNumber();
      await purchaseTickets(amount, state.usdcMint);
      // Refresh state
      const s = await fetchState();
      setState(s);
      if (publicKey) {
        const ui = await fetchUserInfo(publicKey);
        setUserInfo(ui);
      }
    } catch (e) {
      console.error("Purchase failed:", e);
      alert("Purchase failed. Make sure you have enough USDC.");
    }
    setLoading(false);
  };

  const jackpotAmount = state
    ? Math.max(state.userPoolTotal.toNumber(), state.lpPoolTotal.toNumber())
    : 0;

  return (
    <div className="min-h-screen bg-[#fafafa] relative overflow-hidden">
      <DollarRain />

      {/* Header */}
      <header className="relative z-10 flex justify-between items-center p-4 border-b border-[#85bb65]/20">
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2">
            <span className="text-[#85bb65] text-2xl font-bold">$</span>
            <span className="text-xl font-bold text-gray-800">DollarDream</span>
          </div>
          <Link
            href="/lp"
            className="px-3 py-1 text-sm border border-[#85bb65] text-[#85bb65] rounded hover:bg-[#85bb65] hover:text-white transition-colors"
          >
            LP Portal
          </Link>
        </div>
        <WalletMultiButton />
      </header>

      {/* Main Content */}
      <main className="relative z-10 max-w-4xl mx-auto px-4 py-8">
        {/* ASCII Logo */}
        <div className="flex justify-center mb-8">
          <AsciiDollar />
        </div>

        {/* Jackpot Display */}
        <div className="bg-white border-2 border-[#85bb65] rounded-lg p-8 mb-8 shadow-lg">
          <div className="text-center">
            <p className="text-gray-500 uppercase tracking-wider text-sm mb-2">
              Current Jackpot
            </p>
            <div className="flex items-center justify-center gap-2">
              <span className="text-[#85bb65] text-6xl font-bold ascii-pulse">$</span>
              <span className="text-6xl font-bold text-gray-800">
                {formatUsdc(jackpotAmount)}
              </span>
            </div>
            <p className="text-gray-400 mt-2">USDC</p>
          </div>

          <div className="grid grid-cols-3 gap-4 mt-8 pt-8 border-t border-gray-200">
            <div className="text-center">
              <p className="text-gray-500 text-xs uppercase tracking-wider">Round</p>
              <p className="text-2xl font-bold text-[#85bb65]">
                #{state?.currentRound.toString() || "--"}
              </p>
            </div>
            <div className="text-center">
              <p className="text-gray-500 text-xs uppercase tracking-wider">Time Left</p>
              <p className="text-2xl font-bold text-gray-800 font-mono">{timeRemaining}</p>
            </div>
            <div className="text-center">
              <p className="text-gray-500 text-xs uppercase tracking-wider">Players</p>
              <p className="text-2xl font-bold text-[#85bb65]">
                {state ? Math.floor(state.userPoolTotal.toNumber() / state.ticketPrice.toNumber()) : "--"}
              </p>
            </div>
          </div>
        </div>

        {/* Buy Tickets */}
        <div className="bg-white border-2 border-[#85bb65] rounded-lg p-6 mb-8 shadow-lg">
          <h2 className="text-xl font-bold text-gray-800 mb-4 text-center">
            Buy Tickets
          </h2>

          {!connected ? (
            <div className="text-center py-8">
              <p className="text-gray-500 mb-4">Connect your wallet to play</p>
              <pre className="text-[#85bb65] text-xs mb-4">
{`
  ╔════════════════════════╗
  ║   CONNECT WALLET TO    ║
  ║     START PLAYING      ║
  ╚════════════════════════╝
`}
              </pre>
            </div>
          ) : (
            <>
              <div className="flex items-center justify-center gap-4 mb-6">
                <button
                  onClick={() => setTicketCount(Math.max(1, ticketCount - 1))}
                  className="w-12 h-12 rounded-lg border-2 border-[#85bb65] text-[#85bb65] text-2xl font-bold hover:bg-[#85bb65] hover:text-white transition-colors"
                >
                  -
                </button>
                <div className="text-center">
                  <p className="text-4xl font-bold text-gray-800">{ticketCount}</p>
                  <p className="text-gray-500 text-sm">tickets</p>
                </div>
                <button
                  onClick={() => setTicketCount(ticketCount + 1)}
                  className="w-12 h-12 rounded-lg border-2 border-[#85bb65] text-[#85bb65] text-2xl font-bold hover:bg-[#85bb65] hover:text-white transition-colors"
                >
                  +
                </button>
              </div>

              <div className="text-center mb-6">
                <p className="text-gray-500">Total Cost</p>
                <p className="text-3xl font-bold text-[#85bb65]">
                  ${state ? formatUsdc(ticketCount * state.ticketPrice.toNumber()) : "--"} USDC
                </p>
              </div>

              <button
                onClick={handlePurchase}
                disabled={loading || !state}
                className="w-full py-4 bg-[#85bb65] text-white text-xl font-bold rounded-lg hover:bg-[#5a8f3e] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
              >
                {loading ? "Processing..." : "BUY TICKETS"}
              </button>
            </>
          )}
        </div>

        {/* User Info */}
        {connected && userInfo && (
          <div className="bg-white border-2 border-[#85bb65] rounded-lg p-6 mb-8 shadow-lg">
            <h2 className="text-xl font-bold text-gray-800 mb-4 text-center">
              Your Stats
            </h2>
            <div className="grid grid-cols-2 gap-4">
              <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                <p className="text-gray-500 text-sm">This Round</p>
                <p className="text-2xl font-bold text-[#85bb65]">
                  {Math.floor(userInfo.ticketsPurchasedBps.toNumber() / 10000)} tickets
                </p>
              </div>
              <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                <p className="text-gray-500 text-sm">Winnings to Claim</p>
                <p className="text-2xl font-bold text-[#85bb65]">
                  ${formatUsdc(userInfo.winningsClaimable)}
                </p>
              </div>
              <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                <p className="text-gray-500 text-sm">Lifetime Tickets</p>
                <p className="text-2xl font-bold text-gray-800">
                  {userInfo.lifetimeTickets.toString()}
                </p>
              </div>
              <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                <p className="text-gray-500 text-sm">Lifetime Winnings</p>
                <p className="text-2xl font-bold text-gray-800">
                  ${formatUsdc(userInfo.lifetimeWinnings)}
                </p>
              </div>
            </div>
          </div>
        )}

        {/* How It Works */}
        <div className="bg-white border-2 border-[#85bb65] rounded-lg p-6 shadow-lg">
          <h2 className="text-xl font-bold text-gray-800 mb-4 text-center">
            How It Works
          </h2>
          <pre className="text-[#85bb65] text-xs text-center mb-4">
{`
  ╔══════════════════════════════════════╗
  ║  1. BUY TICKETS  -->  $1 USDC EACH   ║
  ║  2. WAIT FOR DRAWING  -->  24 HOURS  ║
  ║  3. WIN THE JACKPOT  -->  $$$$$$$$$  ║
  ╚══════════════════════════════════════╝
`}
          </pre>
          <div className="grid md:grid-cols-3 gap-4 text-center">
            <div className="p-4">
              <p className="text-3xl mb-2">🎫</p>
              <p className="font-bold text-gray-800">Buy Tickets</p>
              <p className="text-gray-500 text-sm">$1 USDC per ticket</p>
            </div>
            <div className="p-4">
              <p className="text-3xl mb-2">⏰</p>
              <p className="font-bold text-gray-800">Daily Drawings</p>
              <p className="text-gray-500 text-sm">Every 24 hours</p>
            </div>
            <div className="p-4">
              <p className="text-3xl mb-2">💰</p>
              <p className="font-bold text-gray-800">Win Big</p>
              <p className="text-gray-500 text-sm">LP-backed jackpots</p>
            </div>
          </div>
        </div>

        {/* Footer */}
        <footer className="mt-8 text-center text-gray-400 text-sm">
          <pre className="text-[#85bb65]/50 text-xs">
{`
  ╔═══════════════════════════════════════════════════════╗
  ║           DOLLAR DREAM - SOLANA JACKPOT               ║
  ║                   DEVNET BETA                         ║
  ╚═══════════════════════════════════════════════════════╝
`}
          </pre>
          <p className="mt-4">
            Program: <code className="text-[#85bb65]">B4n2...3NtD</code>
          </p>
        </footer>
      </main>
    </div>
  );
}
