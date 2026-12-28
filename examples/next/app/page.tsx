import { revalidatePath } from "next/cache";
import Songs from "../sheets/songs.bbx";
import { search, sent } from "./data";

/** A server action. It gets what the reader wrote: check it as any other request. */
async function sendSong(form: { name?: unknown }) {
  "use server";
  if (typeof form?.name !== "string" || !form.name.trim()) throw new Error("A song needs a name");
  sent.song = form.name.trim().slice(0, 80);
  revalidatePath("/");
}

export default async function Page({ searchParams }: { searchParams: Promise<{ q?: string; page?: string }> }) {
  const { q = "", page = "1" } = await searchParams;
  return <Songs {...search(q, Math.max(1, Number(page) || 1))} actions={{ send: sendSong }} />;
}
