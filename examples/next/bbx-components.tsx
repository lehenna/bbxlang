import type { BbxComponents } from "@bbxlang/react";
import { AudioPlayer } from "./app/audio-player";
import type { BbxHosts } from "./app/hosts";
import { SiteSearch } from "./app/site-search";

/** What this site draws in its documents: every imported `.bbx` uses it. */
export const components: BbxComponents<BbxHosts> = {
  "site-search": SiteSearch,
  audio: AudioPlayer,
};
