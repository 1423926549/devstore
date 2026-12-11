import React from "react";
import nova from "./assets/icons/novafiles.png";
import ferro from "./assets/icons/ferrodb-studio.png";
import ashare from "./assets/icons/ashare-radar.png";
import devstore from "./assets/icons/devstore.png";

const ICONS: Record<string, string> = {
  novafiles: nova,
  "ferrodb-studio": ferro,
  "ashare-radar": ashare,
  devstore: devstore,
};

// 运行时由商店清单提供的显示名 / 图标（仓库名字 -> 元数据）
const META: Record<string, { name?: string; icon?: string }> = {};
export function setAppMeta(
  list: Array<{ fullName: string; displayName?: string | null; iconDataUrl?: string | null }>
) {
  for (const k of Object.keys(META)) delete META[k];
  for (const a of list) {
    META[a.fullName] = { name: a.displayName || undefined, icon: a.iconDataUrl || undefined };
  }
}

const GRADS = [
  ["#6d5efc", "#8f5cf7"],
  ["#3b82f6", "#22d3ee"],
  ["#f59e0b", "#ef4444"],
  ["#22c55e", "#10b981"],
  ["#ec4899", "#8b5cf6"],
];

export function baseName(full: string): string {
  return full.split("/")[1] || full;
}

export function AppIcon({
  fullName,
  size = 56,
  radius = 14,
}: {
  fullName: string;
  size?: number;
  radius?: number;
}) {
  const base = baseName(fullName);
  const meta = META[fullName];
  if (meta?.icon) {
    return (
      <img
        src={meta.icon}
        alt={base}
        style={{ width: size, height: size, borderRadius: radius, flex: "0 0 auto", objectFit: "cover" }}
      />
    );
  }
  const src = ICONS[base];
  if (src) {
    return (
      <img
        src={src}
        alt={base}
        style={{ width: size, height: size, borderRadius: radius, flex: "0 0 auto", objectFit: "cover" }}
      />
    );
  }
  const idx = base.split("").reduce((a, c) => a + c.charCodeAt(0), 0) % GRADS.length;
  const [a, b] = GRADS[idx];
  const initial = base.replace(/[-_]/g, " ").trim().charAt(0).toUpperCase();
  return (
    <div
      style={{
        width: size,
        height: size,
        borderRadius: radius,
        flex: "0 0 auto",
        background: `linear-gradient(135deg, ${a}, ${b})`,
        color: "#fff",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        fontSize: size * 0.44,
        fontWeight: 700,
        boxShadow: "0 6px 16px rgba(23,28,52,.14)",
      }}
    >
      {initial}
    </div>
  );
}

export function fmtBytes(n: number): string {
  if (!n) return "—";
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / 1024 / 1024).toFixed(2)} MB`;
}

export function fmtDate(s: string): string {
  if (!s) return "—";
  const d = new Date(s);
  if (isNaN(d.getTime())) return s;
  const p = (x: number) => String(x).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

export function stripV(v: string): string {
  return (v || "").replace(/^v/i, "");
}

const NAMES: Record<string, string> = {
  novafiles: "NovaFiles",
  "ferrodb-studio": "FerroDB Studio",
  "ashare-radar": "A-Share Radar",
  devstore: "DevStore",
};

export function displayName(full: string): string {
  const meta = META[full];
  if (meta?.name) return meta.name;
  const base = baseName(full);
  if (NAMES[base]) return NAMES[base];
  return base.replace(/[-_]/g, " ").replace(/\b\w/g, (c) => c.toUpperCase());
}

export const NavIcon = ({ name }: { name: string }) => {
  const common = {
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    strokeWidth: 1.7,
  } as const;
  switch (name) {
    case "discover":
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="9" />
          <path d="M15.5 8.5l-2 5-5 2 2-5z" />
        </svg>
      );
    case "all":
      return (
        <svg {...common}>
          <rect x="3" y="3" width="7" height="7" rx="1.6" />
          <rect x="14" y="3" width="7" height="7" rx="1.6" />
          <rect x="3" y="14" width="7" height="7" rx="1.6" />
          <rect x="14" y="14" width="7" height="7" rx="1.6" />
        </svg>
      );
    case "updates":
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7v6" />
          <path d="M8.5 10.5L12 14l3.5-3.5" />
        </svg>
      );
    case "installed":
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="9" />
          <path d="M8.5 12l2.5 2.5 4.5-5" />
        </svg>
      );
    case "settings":
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.6 1.6 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.6 1.6 0 0 0-1.8-.3 1.6 1.6 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.6 1.6 0 0 0-1-1.5 1.6 1.6 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.6 1.6 0 0 0 .3-1.8 1.6 1.6 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.6 1.6 0 0 0 1.5-1 1.6 1.6 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.6 1.6 0 0 0 1.8.3H9a1.6 1.6 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.6 1.6 0 0 0 1 1.5 1.6 1.6 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.6 1.6 0 0 0-.3 1.8V9a1.6 1.6 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.6 1.6 0 0 0-1.5 1z" />
        </svg>
      );
    default:
      return null;
  }
};

export const SearchIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
    <circle cx="11" cy="11" r="7" />
    <path d="M20 20l-3.2-3.2" />
  </svg>
);

export const RefreshIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}>
    <path d="M20 11a8 8 0 1 0-2.3 5.7" />
    <path d="M20 5v6h-6" />
  </svg>
);

export const DownloadIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}>
    <path d="M12 4v10" />
    <path d="M8 11l4 4 4-4" />
    <path d="M5 19h14" />
  </svg>
);
