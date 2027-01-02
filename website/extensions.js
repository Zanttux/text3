// extensions.html (#1325): put an extension on the stage. The page is whole
// without this file. Written for Text³, MPL-2.0.
(() => {
  "use strict";
  const $ = (s, from = document) => from.querySelector(s);
  const stage = $(".stage"), said = $(".said"), tiles = [...document.querySelectorAll(".tile")];
  if (!stage || !tiles.length) return;
  let on = tiles[0];

  function wear(tile, speak = true) {
    on = tile;
    const parts = $("template", tile).content.cloneNode(true);
    stage.style.cssText = tile.style.cssText;
    $(".about", stage).replaceWith($(".about", parts));
    $(".shot", stage).replaceWith($(".shot", parts));
    for (const t of tiles) $(".try", t).setAttribute("aria-pressed", t === tile);
    if (!speak) return;
    history.replaceState(null, "", (tile === tiles[0] ? location.pathname : "?extension=" + tile.dataset.id) + location.hash);
    said.textContent = `${tile.dataset.name}, ${tiles.indexOf(tile) + 1} of ${tiles.length}`;
  }

  for (const tile of tiles) {
    const button = $(".try", tile);
    button.hidden = false;
    button.addEventListener("click", ev => {
      wear(tile);
      // Enough of the stage must be in the window to see it change.
      if (stage.getBoundingClientRect().bottom < innerHeight / 2) {
        stage.scrollIntoView({ behavior: "instant" });
        // From the keyboard, the focus goes where the window went.
        if (!ev.detail) $(".name", stage).focus({ preventScroll: true });
      }
    });
  }
  const steer = $(".steer", stage);
  steer.hidden = false;
  steer.addEventListener("click", ev => {
    const button = ev.target.closest("button");
    if (button) wear(tiles[(tiles.indexOf(on) + Number(button.dataset.step) + tiles.length) % tiles.length]);
  });
  const asked = new URLSearchParams(location.search).get("extension");
  wear(tiles.find(t => t.dataset.id === asked) || on, false);
})();
