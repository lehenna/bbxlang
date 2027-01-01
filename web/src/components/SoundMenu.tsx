/**
 * Turns the interface sounds off or changes their volume. Sillar's `preferences`
 * behavior reads and saves every `data-pref` field, so this needs no script.
 * One component for both headers: Astro renders it to plain HTML.
 */
import { translator, type Lang } from "../i18n";
import { ChoiceItem, IconButton, PopoverContent, PopoverRoot, SegmentedRoot, Switch } from "../ui/react";

const PANEL = "sound-panel";

export function SoundMenu({ lang }: { lang: Lang }) {
  const t = translator(lang);
  const levels = [
    { value: "low", label: t("Low") },
    { value: "medium", label: t("Medium") },
    { value: "high", label: t("High") },
  ];
  return (
    <PopoverRoot>
      <IconButton label={t("Sound settings")} icon="volume" popovertarget={PANEL} />
      <PopoverContent id={PANEL} aria-label={t("Sound settings")}>
        <div data-sl="preferences" className="sound-menu">
          <Switch label={t("Sounds")} value="on" data-pref="sound" data-off="off" checked />
          <SegmentedRoot legend={t("Volume")}>
            {levels.map(({ value, label }) => (
              <ChoiceItem key={value} type="radio" name="sound-volume" value={value} label={label} data-pref="volume" checked={value === "medium"} />
            ))}
          </SegmentedRoot>
        </div>
      </PopoverContent>
    </PopoverRoot>
  );
}
