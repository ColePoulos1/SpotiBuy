const form = document.querySelector("#design");
const palette = document.querySelector("#palette");
const cards = [...document.querySelectorAll(".products [aria-haspopup]")];
const dialog = document.querySelector("dialog");
const error = document.querySelector("[role=alert]");
const statusLine = document.querySelector("[role=status]");
const addButtons = document.querySelectorAll("[data-add]");
const cart = document.querySelector("#cart");
const download = document.querySelector("#download");
const cartError = document.querySelector("#cart-error");
let previewsReady = false;
let activeColor = "ink";

async function request(path, options) {
  const response = await fetch(path, options);
  if (!response.ok) throw new Error(await response.text());
  return response;
}

// Only an explicit selection replaces the local draft.
const useAlbum = document.querySelector("#use-album");
const spotify = document.querySelector("#spotify");
spotify.addEventListener("submit", async event => {
  event.preventDefault();
  const fields = spotify.querySelector("fieldset");
  const status = spotify.querySelector("#spotify-status");
  const reference = spotify.querySelector("#reference");
  const art = spotify.querySelector("#album-art");
  fields.disabled = true;
  reference.hidden = true;
  useAlbum.hidden = true;
  useAlbum.onclick = null;
  status.classList.remove("error");
  status.textContent = "Looking up album…";
  try {
    const response = await request("/spotify", { method: "POST", body: spotify.elements.link.value });
    const { name, artists, url, image } = await response.json();
    reference.href = url;
    spotify.querySelector("#album-name").textContent = name;
    spotify.querySelector("#album-artists").textContent = artists.join(", ");
    art.hidden = true;
    art.removeAttribute("src");
    reference.hidden = false;
    status.textContent = "No usable cover available. Choose another album or upload a file.";
    if (!image) return;
    art.src = image;
    try {
      await art.decode();
    } catch {
      return;
    }
    art.hidden = false;
    status.textContent = "";
    useAlbum.hidden = false;
    useAlbum.onclick = () => {
      const [prefix, data] = image.split(",");
      const png = prefix === "data:image/png;base64";
      const bytes = Uint8Array.from(atob(data), char => char.charCodeAt(0));
      const files = new DataTransfer();
      files.items.add(new File([bytes], png ? "cover.png" : "cover.jpg", {
        type: png ? "image/png" : "image/jpeg",
      }));
      const { artist, album, cover } = form.elements;
      artist.value = artists.join(", ");
      album.value = name;
      cover.files = files.files;
      form.requestSubmit();
    };
  } catch (failure) {
    status.classList.add("error");
    status.textContent = failure.message;
  } finally {
    fields.disabled = false;
  }
});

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

// Serialize changes so each add captures the design and color on screen.
function setBusy(busy) {
  useAlbum.disabled = form.querySelector("fieldset").disabled = palette.disabled = busy;
  for (const card of cards) card.disabled = busy || !card.querySelector("img").src;
  for (const button of addButtons) button.disabled = busy || !previewsReady;
  for (const button of cart.querySelectorAll("button")) button.disabled = busy;
  download.disabled = busy || !cart.children.length;
}

function showCart(items) {
  cart.replaceChildren();
  for (const { id, product, color, design } of items) {
    const row = document.createElement("li");
    const details = document.createElement("div");
    const title = document.createElement("small");
    const remove = document.createElement("button");
    const label = document.querySelector(`#${product} span`).textContent;
    details.textContent = `${label} · ${color}`;
    title.textContent = design;
    details.append(title);
    remove.textContent = "Remove";
    remove.setAttribute("aria-label", `Remove ${product} #${id}`);
    remove.addEventListener("click", () => updateCart(`/remove/${id}`));
    row.append(details, remove);
    cart.append(row);
  }
  document.querySelector("#summary").textContent = items.length
    ? `${items.length} ${items.length === 1 ? "item" : "items"}` : "Your cart is empty.";
}

async function updateCart(path) {
  setBusy(true);
  cartError.textContent = "";
  try {
    const response = await request(path, { method: path === "/cart" ? "GET" : "POST" });
    if (path === "/download") {
      const link = document.createElement("a");
      link.href = URL.createObjectURL(await response.blob());
      link.download = "spotibuy.zip";
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    } else {
      showCart(await response.json());
    }
  } catch (failure) {
    if (path === "/cart") document.querySelector("#summary").textContent = "Cart unavailable.";
    cartError.textContent = failure.message;
  } finally {
    setBusy(false);
  }
}

// Keep the last pair visible until both replacements are ready.
async function refresh(applyDesign = false) {
  const color = palette.querySelector(":checked").value;
  setBusy(true);
  error.textContent = "";
  statusLine.textContent = "Preparing previews…";
  const pending = [];
  try {
    if (applyDesign) {
      await upload();
      // A successful upload invalidates the old previews until both images decode.
      previewsReady = false;
    }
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
    previewsReady = true;
    if (applyDesign) document.querySelector("section").scrollIntoView({ block: "nearest" });
  } catch (failure) {
    pending.forEach(image => URL.revokeObjectURL(image.src));
    palette.querySelector(`[value="${activeColor}"]`).checked = true;
    error.textContent = failure.message;
  } finally {
    setBusy(false);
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
for (const button of addButtons) {
  button.addEventListener("click", () => updateCart(`/cart/${button.dataset.add}/${activeColor}`));
}
download.addEventListener("click", () => updateCart("/download"));
updateCart("/cart").then(() => refresh());
