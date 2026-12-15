import type { Dictionary } from "@/content/types";

export function Stats({ dict }: { dict: Dictionary }) {
  return (
    <div className="stats-strip reveal">
      <div className="shell stats-grid">
        {dict.stats.map((stat) => (
          <div className="stat" key={stat.label}>
            <span className="stat-value">{stat.value}</span>
            <span className="stat-label">{stat.label}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
