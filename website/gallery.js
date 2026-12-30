// themes.html (#1154): sort and filter the wall, and put a theme on the
// stage. The page is whole without this file. Written for Text³, MPL-2.0.
(() => {
  "use strict";
  const $ = (s, from = document) => from.querySelector(s);
  const wall = $(".wall"), stage = $(".stage"), tools = $(".tools"), said = $(".said"), sort = $("#sort");
  if (!wall || !stage) return;
  const tiles = [...wall.children], shows = [...document.querySelectorAll("[name=show]")];
  const byName = (a, b) => a.dataset.name.localeCompare(b.dataset.name, "en");
  const orders = {
    mixed: (a, b) => tiles.indexOf(a) - tiles.indexOf(b),
    name: byName,
    newest: (a, b) => b.dataset.added.localeCompare(a.dataset.added) || byName(a, b),
    liked: (a, b) => b.dataset.likes - a.dataset.likes || byName(a, b),
  };
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const lead = tiles.find(t => $(".get", t).getAttribute("href") === $(".get-it").getAttribute("href"));
  let on = lead || tiles[0], wanted = on;

  const show = () => shows.find(r => r.checked).value;
  const seen = () => [...wall.children].filter(t => !t.hidden);
  const id = tile => tile.dataset.file.replace(/\.theme$/, "");

  function address() {
    const q = new URLSearchParams();
    if (on !== lead) q.set("theme", id(on));
    if (show() !== "all") q.set("show", show());
    if (sort.value !== "mixed") q.set("sort", sort.value);
    history.replaceState(null, "", (String(q) ? "?" + q : location.pathname) + location.hash);
  }

  function arrange() {
    wall.append(...[...tiles].sort(orders[sort.value]));
    for (const t of tiles) t.hidden = show() !== "all" && t.dataset.kind !== show();
  }

  function count() {
    const n = seen().length, kind = show() === "all" ? "" : show() + " ";
    const sorted = sort.value === "mixed" ? "" : ", sorted by " + sort.selectedOptions[0].text.toLowerCase();
    said.textContent = `${n} ${kind}theme${n === 1 ? "" : "s"}${sorted}`;
  }

  function dress(tile) {
    on = tile;
    stage.style.cssText = tile.style.cssText;
    const name = $(".name", stage), [first, ...rest] = tile.dataset.name.split(" ");
    const head = document.createElement("span"), tail = document.createElement("b");
    head.textContent = first;
    tail.textContent = rest.join(" ");
    name.replaceChildren(head, ...(rest.length ? [" ", tail] : []));
    const letters = text => [...text].length;
    name.style.setProperty("--n", Math.max(letters(first), ...rest.map(letters), Math.ceil(letters(tile.dataset.name) / 3)));
    $(".meta", stage).replaceChildren(...$(".meta", tile).cloneNode(true).childNodes);
    const get = $(".get-it", stage);
    get.href = $(".get", tile).getAttribute("href");
    $(".vh", get).textContent = " " + tile.dataset.name;
    const like = $(".like", tile);
    $(".like-it", stage).replaceChildren(...(like ? [like.cloneNode(true)] : []));
    for (const t of tiles) $(".try", t).setAttribute("aria-pressed", t === tile);
  }

  // Puts `tile` on the stage. With a `from` in the window, its colours
  // spread from there; the stage takes no clicks meanwhile.
  function wear(tile, from) {
    wanted = tile;
    const list = seen(), place = list.indexOf(tile) + 1;
    const change = () => {
      if (wanted !== tile) return;
      dress(tile);
      address();
      said.textContent = `${tile.dataset.name}, ${tile.dataset.kind}` + (place ? `, ${place} of ${list.length}` : "");
    };
    if (!from || calm.matches || !document.startViewTransition) return change();
    const box = stage.getBoundingClientRect(), root = document.documentElement.style;
    const cx = Math.min(Math.max(from.x - box.left, 0), box.width), cy = Math.min(Math.max(from.y - box.top, 0), box.height);
    root.setProperty("--x", cx + "px");
    root.setProperty("--y", cy + "px");
    root.setProperty("--r", Math.hypot(Math.max(cx, box.width - cx), Math.max(cy, box.height - cy)) + "px");
    document.startViewTransition(change);
  }

  for (const tile of tiles) {
    const button = $(".try", tile);
    button.hidden = false;
    button.addEventListener("click", ev => {
      const box = tile.getBoundingClientRect();
      const x = ev.clientX || box.left + box.width / 2, y = ev.clientY || box.top;
      // Enough of the stage must be in the window to see it change.
      if (stage.getBoundingClientRect().bottom < innerHeight / 2) {
        stage.scrollIntoView({ behavior: "instant" });
        // From the keyboard, the focus goes where the window went.
        if (!ev.detail) $(".name", stage).focus({ preventScroll: true });
      }
      wear(tile, { x, y });
    });
  }
  const steer = $(".steer", stage);
  steer.hidden = tools.hidden = false;
  steer.addEventListener("click", ev => {
    const button = ev.target.closest("button"), list = seen();
    if (!button || !list.length) return;
    const step = Number(button.dataset.step), at = list.indexOf(wanted);
    const next = at < 0 ? (step > 0 ? 0 : list.length - 1) : (at + step + list.length) % list.length;
    wear(list[next]);
  });
  tools.addEventListener("change", () => { arrange(); address(); count(); });

  const asked = new URLSearchParams(location.search);
  const kind = shows.find(r => r.value === asked.get("show")), order = asked.get("sort");
  if (kind) kind.checked = true;
  if ([...sort.options].some(o => o.value === order)) sort.value = order;
  arrange();
  wanted = tiles.find(t => id(t) === asked.get("theme")) || (on.hidden && seen()[0]) || on;
  dress(wanted);
})();
