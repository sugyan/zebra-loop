import { useLayoutEffect, useRef, type ReactNode } from "react";

interface NoticeProps {
  /** Called with the height in px, whenever it changes, and with 0 at the end. */
  onHeight: (height: number) => void;
  children: ReactNode;
}

/**
 * A line above the app that says something about the link. It tells how high it
 * is, so that the board can make room for it.
 */
export function Notice({ onHeight, children }: NoticeProps) {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const notice = ref.current;
    if (!notice) return;
    const measure = () =>
      onHeight(Math.ceil(notice.getBoundingClientRect().height));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(notice);
    return () => {
      observer.disconnect();
      onHeight(0);
    };
  }, [onHeight]);
  return (
    // The space under it is a part of its height.
    <div ref={ref} className="mx-auto max-w-md pb-2">
      <div className="flex min-h-10 items-center justify-center rounded-md bg-amber-100 dark:bg-amber-900/30 dark:text-amber-100">
        {children}
      </div>
    </div>
  );
}
