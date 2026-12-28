"use client";

import type { BbxOfficialProps } from "@bbxlang/react";
import { useState } from "react";

/** Instead of `<audio>`. A real one would share a single player between songs. */
export function AudioPlayer({ src }: BbxOfficialProps<"audio">) {
  const [playing, setPlaying] = useState(false);
  return (
    <button type="button" className="player" aria-pressed={playing} data-src={src} onClick={() => setPlaying(!playing)}>
      {playing ? "Pause" : "Play"}
    </button>
  );
}
