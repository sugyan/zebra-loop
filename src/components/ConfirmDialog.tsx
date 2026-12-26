import { useId, useRef } from "react";
import type { Lang } from "../messages";
import { ModalDialog, closeDialog } from "./ModalDialog";

interface ConfirmDialogProps {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  /** The language of these texts, if the player knows. */
  lang?: Lang;
  onConfirm: () => void;
  onCancel: () => void;
}

/**
 * Asks before something is thrown away. The focus starts on Cancel, so that a
 * key pressed in haste throws nothing away.
 */
export function ConfirmDialog({
  title,
  message,
  confirmLabel,
  cancelLabel,
  lang,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const titleId = useId();
  const cancelRef = useRef<HTMLButtonElement>(null);
  const button =
    "min-h-10 cursor-pointer touch-manipulation rounded-md border px-4 text-sm font-medium";
  return (
    <ModalDialog
      lang={lang}
      labelledBy={titleId}
      initialFocus={cancelRef}
      className="max-w-sm"
      onClose={(answer) => (answer === "confirm" ? onConfirm() : onCancel())}
    >
      <div className="rounded-lg bg-white p-6 text-gray-900 dark:bg-slate-800 dark:text-slate-100">
        <h2 id={titleId} className="mb-2 text-lg font-semibold">
          {title}
        </h2>
        <p className="mb-5 text-sm leading-relaxed">{message}</p>
        <div className="flex justify-end gap-2">
          <button
            ref={cancelRef}
            type="button"
            onClick={(event) => closeDialog(event)}
            className={`${button} border-gray-400 bg-white hover:bg-gray-200 dark:border-slate-500 dark:bg-slate-800 dark:hover:bg-slate-700`}
          >
            {cancelLabel}
          </button>
          <button
            type="button"
            onClick={(event) => closeDialog(event, "confirm")}
            className={`${button} border-red-700 bg-red-700 text-white hover:bg-red-800`}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </ModalDialog>
  );
}
