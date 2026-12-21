const form = document.querySelector("#design");
const palette = document.querySelector("#palette");
const cards = [...document.querySelectorAll(".products [aria-haspopup]")];
const dialog = document.querySelector("dialog");
const shopMode = document.querySelector("#shop-mode");
const itemMode = document.querySelector("#item-mode");
const itemDownload = document.querySelector("#download-item");
const previewStatus = document.querySelector("#preview-status");
const zipFormat = document.querySelector("#zip-format");
const error = document.querySelector("[role=alert]");
const statusLine = document.querySelector("[role=status]");
const addButtons = document.querySelectorAll("[data-add]");
const cart = document.querySelector("#cart");
const download = document.querySelector("#download");
const cartError = document.querySelector("#cart-error");
let selectedCard;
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
  shopMode.disabled = busy;
  itemMode.disabled = busy || !previewsReady;
  for (const card of cards) card.disabled = busy || !previewsReady;
  for (const button of addButtons) button.disabled = busy || !previewsReady;
  for (const button of cart.querySelectorAll("button")) button.disabled = busy;
  zipFormat.disabled = download.disabled = busy || !cart.children.length;
}

function showCart(items) {
  cart.replaceChildren();
  document.querySelector("#count").textContent = items.length;
  if (!items.length) zipFormat.value = "";
  for (const { id, product, color, design, format } of items) {
    const row = document.createElement("li");
    const details = document.createElement("div");
    const title = document.createElement("small");
    const remove = document.createElement("button");
    const label = document.querySelector(`#${product} span`).textContent;
    details.textContent = `${label} · ${color} · ${format.toUpperCase()}`;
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
  const exporting = path.startsWith("/download");
  if (exporting) download.textContent = "Preparing ZIP…";
  cartError.textContent = "";
  try {
    const response = await request(path, { method: path === "/cart" ? "GET" : "POST" });
    if (exporting) {
      const link = document.createElement("a");
      link.href = URL.createObjectURL(await response.blob());
      link.download = "spotibuy.zip";
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    } else {
      const items = await response.json();
      showCart(items);
      if (path.startsWith("/cart/")) {
        const { product, format } = items.at(-1);
        const label = document.querySelector(`#${product} span`).textContent;
        statusLine.textContent = `Added ${label} (${format.toUpperCase()}) to your cart.`;
      }
    }
  } catch (failure) {
    if (path === "/cart") document.querySelector("#summary").textContent = "Cart unavailable.";
    cartError.textContent = failure.message;
  } finally {
    if (exporting) download.textContent = "Download ZIP";
    setBusy(false);
  }
}

function showItem(card) {
  const format = card.dataset.format;
  const image = card.querySelector("img");
  document.querySelector("#preview").textContent = card.querySelector("span").textContent;
  dialog.querySelector("img").replaceWith(image.cloneNode());
  itemMode.querySelector(`[value="${format}"]`).checked = true;
  itemDownload.href = image.src;
  itemDownload.download = `spotibuy-${card.id}-${activeColor}.${format}`;
  itemDownload.textContent = `Download ${format.toUpperCase()}`;
}

// Only commit a new mode after every affected preview has decoded. A card's
// format travels with its image across color changes, uploads and cart adds.
async function refresh({ applyDesign = false, format, item } = {}) {
  const color = palette.querySelector(":checked").value;
  const targets = item ? [item] : cards;
  const focused = document.activeElement;
  setBusy(true);
  error.textContent = "";
  statusLine.textContent = "Preparing previews…";
  if (item) {
    itemDownload.removeAttribute("href");
    previewStatus.textContent = "Preparing preview…";
  }
  const pending = [];
  let previewError = "";
  try {
    if (applyDesign) {
      await upload();
      // A successful upload invalidates the old previews until the full set is ready.
      previewsReady = false;
    }
    const name = await (await request("/collection")).text();
    const blobs = await Promise.all(targets.map(async card =>
      (await request(`/${card.id}/${color}.${format ?? card.dataset.format}`)).blob()
    ));
    for (const blob of blobs) {
      const image = new Image();
      image.src = URL.createObjectURL(blob);
      pending.push(image);
    }
    await Promise.all(pending.map(image => image.decode()));
    targets.forEach(card => {
      const old = card.querySelector("img");
      if (old.src) URL.revokeObjectURL(old.src);
      const image = pending.shift();
      image.alt = name;
      old.replaceWith(image);
      if (format) {
        card.dataset.format = format;
        card.querySelector("b").textContent = format.toUpperCase();
      }
    });
    document.querySelector("#collection").textContent = name;
    activeColor = color;
    previewsReady = true;
    previewStatus.textContent = "";
    if (applyDesign) document.querySelector("section").scrollIntoView({ block: "nearest" });
  } catch (failure) {
    pending.forEach(image => URL.revokeObjectURL(image.src));
    palette.querySelector(`[value="${activeColor}"]`).checked = true;
    if (dialog.open) previewStatus.textContent = failure.message;
    else if (applyDesign) error.textContent = failure.message;
    else previewError = failure.message;
  } finally {
    // Leave both options unselected in a mixed collection, so either resets all cards.
    for (const radio of shopMode.querySelectorAll("input")) {
      radio.checked = cards.every(card => card.dataset.format === radio.value);
    }
    if (dialog.open) showItem(selectedCard);
    setBusy(false);
    if (document.activeElement === document.body) focused.focus({ preventScroll: true });
    statusLine.textContent = previewError || (shopMode.querySelector(":checked")
      ? "Select an image to change its format or download it individually."
      : "Mixed formats. Choose a mode above to change the whole shop.");
  }
}

form.addEventListener("submit", event => {
  event.preventDefault();
  refresh({ applyDesign: true });
});
palette.addEventListener("change", () => refresh());
shopMode.addEventListener("change", event => refresh({ format: event.target.value }));
itemMode.addEventListener("change", event => refresh({ format: event.target.value, item: selectedCard }));
for (const card of cards) {
  card.addEventListener("click", () => {
    selectedCard = card;
    previewStatus.textContent = "";
    showItem(card);
    dialog.showModal();
  });
}
dialog.addEventListener("close", () => {
  if (!dialog.open) dialog.querySelector("img").removeAttribute("src");
});
for (const button of addButtons) {
  button.addEventListener("click", () => {
    const card = document.getElementById(button.dataset.add);
    updateCart(`/cart/${card.id}/${activeColor}.${card.dataset.format}`);
  });
}
download.addEventListener("click", () =>
  updateCart(zipFormat.value ? `/download/${zipFormat.value}` : "/download")
);
updateCart("/cart").then(() => refresh());
