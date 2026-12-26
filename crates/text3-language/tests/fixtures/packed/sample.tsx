import React, { useState } from "react";
// JSX text and template strings use the external scanner.
type Props = { title: string; items: Array<{ id: number; label: string }> };
export function List({ title, items }: Props) {
  const [open, setOpen] = useState<boolean>(false);
  const cls = `list ${open ? "open" : "closed"} n${items.length}`;
  return (
    <section className={cls} data-x={`${title}!`}>
      <h1 onClick={() => setOpen(!open)}>{title} &amp; more</h1>
      {items.map((it) => <li key={it.id}>{it.label}: {`${it.id}`}</li>)}
      <>
        text with <b>bold</b> and entities &copy;
      </>
    </section>
  );
}
