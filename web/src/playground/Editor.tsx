import { EditorState, type Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { useEffect, useRef } from "react";

interface Props {
  value: string;
  extensions: Extension[];
  onChange: (value: string) => void;
  onReady?: (view: EditorView) => void;
  onCursor?: (line: number, col: number) => void;
  label: string;
  hidden?: boolean;
}

/** A thin CodeMirror 6 wrapper. The document is owned by CodeMirror; `value` only seeds it and replaces it when it changes from outside. */
export function Editor({ value, extensions, onChange, onReady, onCursor, label, hidden }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const cb = useRef({ onChange, onCursor });
  cb.current = { onChange, onCursor };

  useEffect(() => {
    const v = new EditorView({
      parent: host.current!,
      state: EditorState.create({
        doc: value,
        extensions: [
          ...extensions,
          EditorView.contentAttributes.of({ "aria-label": label }),
          EditorView.updateListener.of((u) => {
            if (u.docChanged) cb.current.onChange(u.state.doc.toString());
            if (u.selectionSet || u.docChanged) {
              const pos = u.state.selection.main.head;
              const line = u.state.doc.lineAt(pos);
              cb.current.onCursor?.(line.number, pos - line.from + 1);
            }
          }),
        ],
      }),
    });
    view.current = v;
    onReady?.(v);
    return () => v.destroy();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Outside changes (example picked, format, fix all).
  useEffect(() => {
    const v = view.current;
    if (v && v.state.doc.toString() !== value) {
      const head = Math.min(v.state.selection.main.head, value.length);
      v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: value }, selection: { anchor: head } });
    }
  }, [value]);

  useEffect(() => {
    if (!hidden) view.current?.requestMeasure();
  }, [hidden]);

  return <div ref={host} className="pg-editor" hidden={hidden} />;
}
