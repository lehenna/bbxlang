import { GITHUB, ICONS, type IconName } from "../lib/icons";

export type { IconName };

export function Icon({ name }: { name: IconName }) {
  if (name === "github") {
    return (
      <svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true" className="ic">
        <path d={GITHUB} />
      </svg>
    );
  }
  return (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className="ic">
      <path d={ICONS[name]} />
    </svg>
  );
}
