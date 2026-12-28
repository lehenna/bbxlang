/** Shareable state in the URL hash: deflate-raw + base64url. */
export interface State {
  source: string;
  data: string;
}

const KEY = "bbx-playground-v2";

function toB64(bytes: Uint8Array): string {
  let s = "";
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function fromB64(s: string): Uint8Array {
  const bin = atob(s.replace(/-/g, "+").replace(/_/g, "/"));
  return Uint8Array.from(bin, (c) => c.charCodeAt(0));
}

async function pipe(bytes: Uint8Array, stream: CompressionStream | DecompressionStream): Promise<Uint8Array> {
  const out = new Response(new Blob([bytes as BlobPart]).stream().pipeThrough(stream));
  return new Uint8Array(await out.arrayBuffer());
}

export async function encode(state: State): Promise<string> {
  const json = new TextEncoder().encode(JSON.stringify([state.source, state.data]));
  return toB64(await pipe(json, new CompressionStream("deflate-raw")));
}

export async function decode(hash: string): Promise<State | null> {
  try {
    const bytes = await pipe(fromB64(hash), new DecompressionStream("deflate-raw"));
    const [source, data] = JSON.parse(new TextDecoder().decode(bytes));
    if (typeof source !== "string" || typeof data !== "string") return null;
    return { source, data };
  } catch {
    return null;
  }
}

export async function load(lang: string): Promise<State | null> {
  const m = /[#&]code=([\w-]+)/.exec(location.hash);
  if (m) {
    const s = await decode(m[1]);
    if (s) return s;
  }
  try {
    const saved = localStorage.getItem(`${KEY}-${lang}`);
    if (saved) return JSON.parse(saved) as State;
  } catch {
    /* ignore */
  }
  return null;
}

export function save(lang: string, state: State) {
  try {
    localStorage.setItem(`${KEY}-${lang}`, JSON.stringify(state));
  } catch {
    /* storage full or disabled */
  }
}
