import {
  useEffect,
  useRef,
  type MouseEvent,
  type ReactNode,
  type RefObject,
} from "react";
import type { Lang } from "../messages";

interface ModalDialogProps {
  /** The language of what is in it, if the player knows. */
  lang?: Lang;
  /** The id of the heading that names the dialog. */
  labelledBy: string;
  /** What has the focus when the dialog opens. */
  initialFocus: RefObject<HTMLElement | null>;
  /** The classes that set how wide the dialog gets. */
  className: string;
  /**
   * Called once the player has closed the dialog, with the answer that was
   * given to `closeDialog`. The answer is empty if there was none, as after
   * Escape or a click beside the dialog.
   */
  onClose: (answer: string) => void;
  children: ReactNode;
}

/** Closes the dialog that a button is in. */
export function closeDialog(event: MouseEvent, answer?: string) {
  event.currentTarget.closest("dialog")?.close(answer);
}

/**
 * A window over the page, open for as long as it is rendered. It is a native
 * modal `<dialog>`: the browser keeps the focus and the pointer inside, closes
 * it on Escape and gives the focus back to what had it before. The page behind
 * it does not scroll (see `.zebra-dialog` in `styles/app.css`).
 */
export function ModalDialog({
  lang,
  labelledBy,
  initialFocus,
  className,
  onClose,
  children,
}: ModalDialogProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  // The cleanup below closes the dialog too, and that is no answer of the
  // player: under StrictMode the dialog would shut as soon as it opens.
  const closedByCleanupRef = useRef(false);
  // Whether the pointer went down beside the panel.
  const downBesideRef = useRef(false);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    // The page gives up the room of its scroll bar under the dialog, and keeps
    // that much free at its edge, so that nothing on it moves.
    const page = document.documentElement;
    const widthOf = () => page.getBoundingClientRect().width;
    const before = widthOf();
    dialog.showModal();
    page.style.setProperty("--zebra-scroll-bar", `${widthOf() - before}px`);
    initialFocus.current?.focus();
    return () => {
      page.style.removeProperty("--zebra-scroll-bar");
      if (!dialog.open) return;
      closedByCleanupRef.current = true;
      dialog.close();
    };
  }, [initialFocus]);

  return (
    <dialog
      ref={dialogRef}
      lang={lang}
      aria-labelledby={labelledBy}
      onClose={(event) => {
        if (closedByCleanupRef.current) closedByCleanupRef.current = false;
        else onClose(event.currentTarget.returnValue);
      }}
      // The panel fills the dialog up to its padding, so that what happens on
      // the dialog itself happens beside the panel. A click does also when the
      // pointer went down in the panel, to select text, and up beside it. That
      // one closes nothing.
      onPointerDown={(event) => {
        downBesideRef.current = event.target === event.currentTarget;
      }}
      onClick={(event) => {
        if (downBesideRef.current && event.target === event.currentTarget) {
          closeDialog(event);
        }
      }}
      className={`zebra-dialog m-auto w-full bg-transparent p-4 backdrop:bg-black/50 dark:backdrop:bg-black/60 ${className}`}
    >
      {children}
    </dialog>
  );
}
