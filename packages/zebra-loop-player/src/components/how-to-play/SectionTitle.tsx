/**
 * The heading of a section of How to play. It takes the focus when the contents
 * lead to it, so that the keys go on from there.
 */
export function SectionTitle({
  id,
  children,
}: {
  id: string;
  children: string;
}) {
  return (
    <h3
      id={id}
      tabIndex={-1}
      className="mb-2 rounded-sm text-base font-semibold focus-visible:outline-2 focus-visible:outline-blue-600 dark:focus-visible:outline-blue-400"
    >
      {children}
    </h3>
  );
}
