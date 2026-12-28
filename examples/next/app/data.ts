const NAMES = ["Aurora", "Bassline", "Comet", "Drift", "Echo", "Firefly", "Glass", "Harbor", "Ivory", "Jade", "Kite", "Lumen"];
const PAGE = 6;

export const songs = NAMES.map((name, i) => ({ id: name.toLowerCase(), name, artist: `Artist ${(i % 4) + 1}`, src: `/audio/${name.toLowerCase()}.mp3` }));

/** What readers send. A real app has a database. */
export const sent = { song: "", notes: new Map<string, string>() };

export function search(q: string, page: number) {
  const found = songs.filter((song) => song.name.toLowerCase().includes(q.toLowerCase()));
  return { q, page, pages: Math.max(1, Math.ceil(found.length / PAGE)), total: found.length, songs: found.slice((page - 1) * PAGE, page * PAGE), sent: sent.song, now: new Date().toISOString() };
}
