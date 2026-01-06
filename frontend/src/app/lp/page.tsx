"use client";

import { useEffect, useState } from "react";
import { useWallet } from "@solana/wallet-adapter-react";
import dynamic from "next/dynamic";
import Link from "next/link";
import { useProgram, JackpotState, LpInfo } from "../../hooks/useProgram";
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

export default function LpAdmin() {
  const wallet = useWallet();
  const {
    fetchState,
    fetchLpInfo,
    lpDeposit,
    lpWithdraw,
    lpClaimFees,
    connected,
    publicKey,
  } = useProgram();

  const [state, setState] = useState<JackpotState | null>(null);
  const [lpInfo, setLpInfo] = useState<LpInfo | null>(null);
  const [depositAmount, setDepositAmount] = useState("");
  const [riskPercentage, setRiskPercentage] = useState(50);
  const [withdrawAmount, setWithdrawAmount] = useState("");
  const [loading, setLoading] = useState(false);
  const [activeTab, setActiveTab] = useState<"deposit" | "withdraw" | "claim">("deposit");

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

  // Fetch LP info when connected
  useEffect(() => {
    const load = async () => {
      if (publicKey) {
        const info = await fetchLpInfo(publicKey);
        setLpInfo(info);
      }
    };
    load();
  }, [publicKey, fetchLpInfo]);

  const handleDeposit = async () => {
    if (!state || !depositAmount) return;
    setLoading(true);
    try {
      const amount = Math.floor(parseFloat(depositAmount) * 1_000_000);
      console.log("Deposit amount (lamports):", amount);
      console.log("Min deposit (lamports):", state.minLpDeposit.toString());
      console.log("Risk percentage:", riskPercentage);
      const tx = await lpDeposit(amount, riskPercentage, state.usdcMint);
      console.log("Deposit successful! Tx:", tx);
      alert("Deposit successful!");
      setDepositAmount("");
      // Refresh after a short delay to let the chain update
      setTimeout(async () => {
        const s = await fetchState();
        setState(s);
        if (publicKey) {
          const info = await fetchLpInfo(publicKey);
          setLpInfo(info);
        }
      }, 2000);
    } catch (e) {
      console.error("Deposit failed:", e);
      alert("Deposit failed. Make sure you have enough USDC and meet minimum deposit requirements.");
    }
    setLoading(false);
  };

  const handleWithdraw = async () => {
    if (!state || !withdrawAmount) return;
    setLoading(true);
    try {
      const amount = parseFloat(withdrawAmount) * 1_000_000;
      await lpWithdraw(amount, state.usdcMint);
      // Refresh
      const s = await fetchState();
      setState(s);
      if (publicKey) {
        const info = await fetchLpInfo(publicKey);
        setLpInfo(info);
      }
      setWithdrawAmount("");
    } catch (e) {
      console.error("Withdraw failed:", e);
      alert("Withdraw failed. Check cooldown period and available balance.");
    }
    setLoading(false);
  };

  const handleClaimFees = async () => {
    if (!state) return;
    setLoading(true);
    try {
      await lpClaimFees(state.usdcMint);
      // Refresh
      if (publicKey) {
        const info = await fetchLpInfo(publicKey);
        setLpInfo(info);
      }
    } catch (e) {
      console.error("Claim failed:", e);
      alert("Claim failed. You may have no fees to claim.");
    }
    setLoading(false);
  };

  const unclaimedFees = lpInfo
    ? (lpInfo.feesClaimable?.toNumber?.() ?? Number(lpInfo.feesClaimable) ?? 0)
    : 0;

  return (
    <div className="min-h-screen bg-[#fafafa]">
      {/* Header */}
      <header className="flex justify-between items-center p-4 border-b border-[#85bb65]/20">
        <div className="flex items-center gap-4">
          <Link href="/" className="flex items-center gap-2 hover:opacity-80">
            <span className="text-[#85bb65] text-2xl font-bold">$</span>
            <span className="text-xl font-bold text-gray-800">DollarDream</span>
          </Link>
          <span className="text-gray-400">|</span>
          <span className="text-lg font-semibold text-[#85bb65]">LP Portal</span>
        </div>
        <WalletMultiButton />
      </header>

      {/* Main Content */}
      <main className="max-w-4xl mx-auto px-4 py-8">
        {/* ASCII Header */}
        <div className="text-center mb-8">
          <pre className="text-[#85bb65] text-xs inline-block">
{`
╔═══════════════════════════════════════════════╗
║     LIQUIDITY PROVIDER ADMIN PANEL            ║
║        Provide liquidity, earn fees           ║
╚═══════════════════════════════════════════════╝
`}
          </pre>
        </div>

        {/* Pool Stats */}
        <div className="bg-white border-2 border-[#85bb65] rounded-lg p-6 mb-8 shadow-lg">
          <h2 className="text-xl font-bold text-gray-800 mb-4 text-center">Pool Statistics</h2>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
            <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
              <p className="text-gray-500 text-xs uppercase">Total LP Pool</p>
              <p className="text-xl font-bold text-[#85bb65]">
                ${state ? formatUsdc(state.lpPoolTotal) : "--"}
              </p>
            </div>
            <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
              <p className="text-gray-500 text-xs uppercase">Pool Cap</p>
              <p className="text-xl font-bold text-gray-800">
                ${state ? formatUsdc(state.lpPoolCap) : "--"}
              </p>
            </div>
            <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
              <p className="text-gray-500 text-xs uppercase">Active LPs</p>
              <p className="text-xl font-bold text-[#85bb65]">
                {state?.currentLpCount || "--"} / {state?.maxLpCount || "--"}
              </p>
            </div>
            <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
              <p className="text-gray-500 text-xs uppercase">Min Deposit</p>
              <p className="text-xl font-bold text-gray-800">
                ${state ? formatUsdc(state.minLpDeposit) : "--"}
              </p>
            </div>
          </div>
        </div>

        {!connected ? (
          <div className="bg-white border-2 border-[#85bb65] rounded-lg p-8 shadow-lg text-center">
            <pre className="text-[#85bb65] text-xs mb-4">
{`
╔════════════════════════════════════╗
║   CONNECT WALLET TO ACCESS LP      ║
║          ADMIN PANEL               ║
╚════════════════════════════════════╝
`}
            </pre>
            <p className="text-gray-500">Connect your wallet to deposit, withdraw, or claim fees</p>
          </div>
        ) : (
          <>
            {/* Your LP Position */}
            <div className="bg-white border-2 border-[#85bb65] rounded-lg p-6 mb-8 shadow-lg">
              <h2 className="text-xl font-bold text-gray-800 mb-4 text-center">Your LP Position</h2>
              {lpInfo && lpInfo.isActive ? (
                <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                  <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                    <p className="text-gray-500 text-xs uppercase">Principal</p>
                    <p className="text-xl font-bold text-[#85bb65]">
                      ${formatUsdc(lpInfo.principal)}
                    </p>
                  </div>
                  <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                    <p className="text-gray-500 text-xs uppercase">At Risk ({lpInfo.riskPercentage}%)</p>
                    <p className="text-xl font-bold text-gray-800">
                      ${formatUsdc(lpInfo.stake)}
                    </p>
                  </div>
                  <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                    <p className="text-gray-500 text-xs uppercase">Lifetime Fees</p>
                    <p className="text-xl font-bold text-[#85bb65]">
                      ${formatUsdc(lpInfo.lifetimeFeesEarned)}
                    </p>
                  </div>
                  <div className="text-center p-4 bg-[#f0f7ec] rounded-lg">
                    <p className="text-gray-500 text-xs uppercase">Claimable</p>
                    <p className="text-xl font-bold text-green-600">
                      ${formatUsdc(unclaimedFees)}
                    </p>
                  </div>
                </div>
              ) : (
                <div className="text-center py-4">
                  <p className="text-gray-500">You haven&apos;t deposited as an LP yet</p>
                </div>
              )}
            </div>

            {/* Action Tabs */}
            <div className="bg-white border-2 border-[#85bb65] rounded-lg shadow-lg overflow-hidden">
              <div className="flex border-b border-[#85bb65]/20">
                <button
                  onClick={() => setActiveTab("deposit")}
                  className={`flex-1 py-3 font-semibold transition-colors ${
                    activeTab === "deposit"
                      ? "bg-[#85bb65] text-white"
                      : "text-gray-600 hover:bg-[#f0f7ec]"
                  }`}
                >
                  Deposit
                </button>
                <button
                  onClick={() => setActiveTab("withdraw")}
                  className={`flex-1 py-3 font-semibold transition-colors ${
                    activeTab === "withdraw"
                      ? "bg-[#85bb65] text-white"
                      : "text-gray-600 hover:bg-[#f0f7ec]"
                  }`}
                >
                  Withdraw
                </button>
                <button
                  onClick={() => setActiveTab("claim")}
                  className={`flex-1 py-3 font-semibold transition-colors ${
                    activeTab === "claim"
                      ? "bg-[#85bb65] text-white"
                      : "text-gray-600 hover:bg-[#f0f7ec]"
                  }`}
                >
                  Claim Fees
                </button>
              </div>

              <div className="p-6">
                {activeTab === "deposit" && (
                  <div className="space-y-4">
                    <div>
                      <label className="block text-gray-600 text-sm mb-2">Deposit Amount (USDC)</label>
                      <input
                        type="number"
                        value={depositAmount}
                        onChange={(e) => setDepositAmount(e.target.value)}
                        placeholder="Enter amount..."
                        className="w-full px-4 py-3 border-2 border-[#85bb65]/30 rounded-lg focus:border-[#85bb65] focus:outline-none"
                      />
                      {state && (
                        <p className="text-gray-400 text-xs mt-1">
                          Minimum: ${formatUsdc(state.minLpDeposit)} USDC
                        </p>
                      )}
                    </div>
                    <div>
                      <label className="block text-gray-600 text-sm mb-2">
                        Risk Percentage: {riskPercentage}%
                      </label>
                      <input
                        type="range"
                        min="1"
                        max="100"
                        value={riskPercentage}
                        onChange={(e) => setRiskPercentage(parseInt(e.target.value))}
                        className="w-full accent-[#85bb65]"
                      />
                      <div className="flex justify-between text-xs text-gray-400">
                        <span>1% (Low Risk)</span>
                        <span>100% (High Risk)</span>
                      </div>
                    </div>
                    <button
                      onClick={handleDeposit}
                      disabled={loading || !depositAmount}
                      className="w-full py-4 bg-[#85bb65] text-white text-xl font-bold rounded-lg hover:bg-[#5a8f3e] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      {loading ? "Processing..." : "DEPOSIT"}
                    </button>
                  </div>
                )}

                {activeTab === "withdraw" && (
                  <div className="space-y-4">
                    <div>
                      <label className="block text-gray-600 text-sm mb-2">Withdraw Amount (USDC)</label>
                      <input
                        type="number"
                        value={withdrawAmount}
                        onChange={(e) => setWithdrawAmount(e.target.value)}
                        placeholder="Enter amount..."
                        className="w-full px-4 py-3 border-2 border-[#85bb65]/30 rounded-lg focus:border-[#85bb65] focus:outline-none"
                      />
                      {lpInfo && (
                        <p className="text-gray-400 text-xs mt-1">
                          Available: ${formatUsdc(lpInfo.principal)} USDC
                        </p>
                      )}
                    </div>
                    {lpInfo && (
                      <button
                        onClick={() => {
                          const val = lpInfo.principal?.toNumber?.() ?? Number(lpInfo.principal) ?? 0;
                          setWithdrawAmount((val / 1_000_000).toString());
                        }}
                        className="text-[#85bb65] text-sm hover:underline"
                      >
                        Withdraw Max
                      </button>
                    )}
                    <button
                      onClick={handleWithdraw}
                      disabled={loading || !withdrawAmount || !lpInfo}
                      className="w-full py-4 bg-[#85bb65] text-white text-xl font-bold rounded-lg hover:bg-[#5a8f3e] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      {loading ? "Processing..." : "WITHDRAW"}
                    </button>
                  </div>
                )}

                {activeTab === "claim" && (
                  <div className="space-y-4 text-center">
                    <div className="py-8">
                      <p className="text-gray-500 text-sm mb-2">Unclaimed Fees</p>
                      <p className="text-4xl font-bold text-[#85bb65]">
                        ${formatUsdc(unclaimedFees)} USDC
                      </p>
                    </div>
                    <button
                      onClick={handleClaimFees}
                      disabled={loading || unclaimedFees <= 0}
                      className="w-full py-4 bg-[#85bb65] text-white text-xl font-bold rounded-lg hover:bg-[#5a8f3e] transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      {loading ? "Processing..." : "CLAIM FEES"}
                    </button>
                  </div>
                )}
              </div>
            </div>

            {/* How LP Works */}
            <div className="bg-white border-2 border-[#85bb65] rounded-lg p-6 mt-8 shadow-lg">
              <h2 className="text-xl font-bold text-gray-800 mb-4 text-center">How LP Works</h2>
              <pre className="text-[#85bb65] text-xs text-center mb-4">
{`
╔══════════════════════════════════════════════════════╗
║  1. DEPOSIT USDC  -->  SET YOUR RISK PERCENTAGE      ║
║  2. EARN FEES     -->  FROM EVERY TICKET PURCHASE    ║
║  3. RISK/REWARD   -->  HIGHER RISK = MORE FEES       ║
╚══════════════════════════════════════════════════════╝
`}
              </pre>
              <div className="grid md:grid-cols-3 gap-4 text-center text-sm">
                <div className="p-3">
                  <p className="font-bold text-gray-800">Risk Percentage</p>
                  <p className="text-gray-500">Determines how much of your deposit backs jackpots</p>
                </div>
                <div className="p-3">
                  <p className="font-bold text-gray-800">Fee Earnings</p>
                  <p className="text-gray-500">Proportional to your deposit and risk level</p>
                </div>
                <div className="p-3">
                  <p className="font-bold text-gray-800">Withdrawals</p>
                  <p className="text-gray-500">Subject to cooldown period after deposit</p>
                </div>
              </div>
            </div>
          </>
        )}

        {/* Back Link */}
        <div className="mt-8 text-center">
          <Link href="/" className="text-[#85bb65] hover:underline">
            ← Back to Lottery
          </Link>
        </div>
      </main>
    </div>
  );
}
