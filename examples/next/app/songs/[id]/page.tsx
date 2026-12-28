import { notFound } from "next/navigation";
import { revalidatePath } from "next/cache";
import Song from "../../../sheets/song.bbx";
import { sent, songs } from "../../data";

export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const song = songs.find((song) => song.id === id);
  if (!song) notFound();

  /** The same name as in the other page, and another action: each page gives its own. */
  async function sendNote(form: { note?: unknown }) {
    "use server";
    if (typeof form?.note !== "string") throw new Error("A note is a text");
    sent.notes.set(id, form.note.slice(0, 200));
    revalidatePath(`/songs/${id}`);
  }

  return <Song {...song} note={sent.notes.get(id)} actions={{ send: sendNote }} />;
}
