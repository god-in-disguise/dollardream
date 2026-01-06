"use client";

import { useEffect, useState } from "react";

const DOLLAR_FRAMES = [
  `
    ██████╗  ██████╗ ██╗     ██╗      █████╗ ██████╗
    ██╔══██╗██╔═══██╗██║     ██║     ██╔══██╗██╔══██╗
    ██║  ██║██║   ██║██║     ██║     ███████║██████╔╝
    ██║  ██║██║   ██║██║     ██║     ██╔══██║██╔══██╗
    ██████╔╝╚██████╔╝███████╗███████╗██║  ██║██║  ██║
    ╚═════╝  ╚═════╝ ╚══════╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝
`,
  `
    ▓▓▓▓▓▓╗  ▓▓▓▓▓▓╗ ▓▓╗     ▓▓╗      █████╗ ▓▓▓▓▓▓╗
    ▓▓╔══▓▓╗▓▓╔═══▓▓╗▓▓║     ▓▓║     ▓▓╔══▓▓╗▓▓╔══▓▓╗
    ▓▓║  ▓▓║▓▓║   ▓▓║▓▓║     ▓▓║     ▓▓▓▓▓▓▓║▓▓▓▓▓▓╔╝
    ▓▓║  ▓▓║▓▓║   ▓▓║▓▓║     ▓▓║     ▓▓╔══▓▓║▓▓╔══▓▓╗
    ▓▓▓▓▓▓╔╝╚▓▓▓▓▓▓╔╝▓▓▓▓▓▓▓╗▓▓▓▓▓▓▓╗▓▓║  ▓▓║▓▓║  ▓▓║
    ╚═════╝  ╚═════╝ ╚══════╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝
`,
];

const DOLLAR_SIGN = `
       ▄▄▄▄▄▄▄
      ██╔════╝
      ██║  ▄▄▄
      ╚██████╔╝
       ╚═══██║
      ▄▄▄▄▄██║
      ╚══════╝
`;

const BIG_DOLLAR = `
            ████████
          ██        ██
        ██    ████    ██
       ██   ██    ██   ██
       ██   ██         ██
        ██   ████████ ██
         ██         ████
       ██   ██    ██   ██
       ██    ██████    ██
        ██            ██
          ██        ██
            ████████
               ██
               ██
`;

const JACKPOT_DOLLAR = `
     ╔═══════════════════════╗
     ║    ▄▄▄▄      ▄▄▄▄     ║
     ║   █    █    █    █    ║
     ║   █         █         ║
     ║    ▀▀▀▀▀    ▀▀▀▀▀     ║
     ║         █         █   ║
     ║   █    █    █    █    ║
     ║    ▀▀▀▀      ▀▀▀▀     ║
     ╚═══════════════════════╝
`;

export const AsciiDollar = () => {
  const [frame, setFrame] = useState(0);

  useEffect(() => {
    const interval = setInterval(() => {
      setFrame((f) => (f + 1) % DOLLAR_FRAMES.length);
    }, 500);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="ascii-float">
      <pre className="text-[#85bb65] ascii-pulse text-xs sm:text-sm md:text-base whitespace-pre font-mono leading-none">
        {DOLLAR_FRAMES[frame]}
      </pre>
    </div>
  );
};

export const DollarSign = () => {
  return (
    <pre className="text-[#85bb65] ascii-pulse text-2xl whitespace-pre font-mono leading-none ascii-float">
      {DOLLAR_SIGN}
    </pre>
  );
};

export const BigDollar = () => {
  return (
    <pre className="text-[#85bb65] ascii-pulse text-xs whitespace-pre font-mono leading-none">
      {BIG_DOLLAR}
    </pre>
  );
};

export const DollarRain = () => {
  const [dollars, setDollars] = useState<{ id: number; left: number; delay: number }[]>([]);

  useEffect(() => {
    const newDollars = Array.from({ length: 15 }, (_, i) => ({
      id: i,
      left: Math.random() * 100,
      delay: Math.random() * 4,
    }));
    setDollars(newDollars);
  }, []);

  return (
    <div className="fixed inset-0 overflow-hidden pointer-events-none z-0">
      {dollars.map((d) => (
        <div
          key={d.id}
          className="absolute dollar-rain text-[#85bb65] opacity-20 text-2xl font-mono"
          style={{
            left: `${d.left}%`,
            animationDelay: `${d.delay}s`,
          }}
        >
          $
        </div>
      ))}
    </div>
  );
};
