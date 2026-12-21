const form = document.querySelector("#design");
const palette = document.querySelector("#palette");
const cards = [...document.querySelectorAll(".products button")];
const dialog = document.querySelector("dialog");
const error = document.querySelector("[role=alert]");
const statusLine = document.querySelector("[role=status]");
let activeColor = "ink";

async function request(path, options) {
  const response = await fetch(path, options);
  if (!response.ok) throw new Error(await response.text());
  return response;
}

function encodeName(value) {
  return btoa(String.fromCharCode(...new TextEncoder().encode(value)));
}

async function upload() {
  const { artist, album, cover } = form.elements;
  const file = cover.files[0];
  if (file.size > 8 * 1024 * 1024) throw new Error("Cover exceeds the 8 MiB file limit.");
  await request("/design", {
    method: "POST",
    headers: { "X-Artist": encodeName(artist.value), "X-Album": encodeName(album.value) },
    body: file,
  });
}

// Keep the last pair visible until both replacements are ready.
async function refresh(applyDesign = false) {
  const color = palette.querySelector(":checked").value;
  const controls = [form.querySelector("fieldset"), palette, ...cards];
  controls.forEach(control => control.disabled = true);
  error.textContent = "";
  statusLine.textContent = "Preparing previews…";
  const pending = [];
  try {
    if (applyDesign) await upload();
    const name = await (await request("/collection")).text();
    const blobs = await Promise.all(cards.map(async card =>
      (await request(`/${card.id}/${color}`)).blob()
    ));
    for (const blob of blobs) {
      const image = new Image();
      image.src = URL.createObjectURL(blob);
      pending.push(image);
    }
    await Promise.all(pending.map(image => image.decode()));
    cards.forEach(card => {
      const old = card.querySelector("img");
      if (old.src) URL.revokeObjectURL(old.src);
      const image = pending.shift();
      image.alt = name;
      old.replaceWith(image);
    });
    document.querySelector("#collection").textContent = name;
    activeColor = color;
    if (applyDesign) document.querySelector("section").scrollIntoView({ block: "nearest" });
  } catch (failure) {
    pending.forEach(image => URL.revokeObjectURL(image.src));
    palette.querySelector(`[value="${activeColor}"]`).checked = true;
    error.textContent = failure.message;
  } finally {
    controls.forEach(control => control.disabled = false);
    cards.forEach(card => card.disabled = !card.querySelector("img").src);
    statusLine.textContent = cards[0].disabled ? "" : "Select a product to enlarge the preview.";
  }
}

form.addEventListener("submit", event => {
  event.preventDefault();
  refresh(true);
});
palette.addEventListener("change", () => refresh());
for (const card of cards) {
  card.addEventListener("click", () => {
    document.querySelector("#preview").textContent = card.querySelector("span").textContent;
    dialog.querySelector("img").replaceWith(card.querySelector("img").cloneNode());
    dialog.showModal();
  });
}
dialog.addEventListener("close", () => {
  if (!dialog.open) dialog.querySelector("img").removeAttribute("src");
});
refresh();
