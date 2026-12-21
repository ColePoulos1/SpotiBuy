"""Run after cargo build --locked. Requires Python Playwright and Chromium."""

import base64
import json
import os
import shutil
import subprocess
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright


PRODUCTS = {
    "tee": "Tour tee",
    "poster": "Art print",
    "vinyl": "Vinyl sleeve",
    "cassette": "Cassette",
}


def switch(page, scope, mode):
    radio = page.locator(f"#{scope}-mode input[value={mode}]")
    expect(radio).to_be_enabled()
    page.locator(f"#{scope}-mode label:has(input[value={mode}])").click()
    expect(radio).to_be_enabled()
    expect(radio).to_be_checked()


def png_snapshot(page, product):
    image = page.locator(f"#{product} img")
    expect(image).to_have_js_property("naturalWidth", 1400)
    expect(image).to_have_js_property("naturalHeight", 1400)
    # Transfer binary previews as base64 to avoid UTF-8 decoding or a huge array of ints.
    data = image.evaluate("""async img => {
        const blob = await (await fetch(img.src)).blob();
        const reader = new FileReader();
        const result = new Promise(resolve => reader.onload = () => resolve(reader.result));
        reader.readAsDataURL(blob);
        return result;
    }""")
    prefix, payload = data.split(",", 1)
    assert prefix == "data:image/png;base64"
    return base64.b64decode(payload)


def download_item(page, product, color, mode, expected):
    thumbnail = page.locator(f"#{product} img")
    expect(page.locator("dialog img")).to_have_attribute("src", thumbnail.get_attribute("src"))
    with page.expect_download() as event:
        page.locator("#download-item").click()
    assert event.value.suggested_filename == f"spotibuy-{product}-{color}.{mode}"
    assert event.value.path().read_bytes() == expected


def inspect_product(page, product, title, color):
    """Check the thumbnail and the enlarged view of the very same SVG."""
    card = page.locator(f"#{product}")
    thumbnail = card.locator("img")
    expect(thumbnail).to_be_visible()
    expect(thumbnail).to_have_attribute("alt", title)
    card.click()
    dialog = page.get_by_role("dialog")
    expect(dialog).to_have_accessible_name(PRODUCTS[product])
    preview = dialog.locator("img")
    expect(preview).to_be_visible()
    expect(preview).to_have_attribute("src", thumbnail.get_attribute("src"))
    preview.evaluate("img => img.decode()")
    box = preview.bounding_box()
    assert thumbnail.bounding_box()["width"] < box["width"] <= page.viewport_size["width"]
    assert box["height"] <= page.viewport_size["height"]
    if page.viewport_size["width"] >= 1440:
        assert box["width"] >= 800 and box["height"] >= 900
    svg = ElementTree.fromstring(snapshot(page, product))
    assert svg.get("viewBox") == "0 0 800 900"
    assert svg.find("{*}title").text == f"{title} — {PRODUCTS[product]}"
    assert svg.find(f".//*[@fill='{color}']") is not None
    captions = [node.text for node in svg.findall(".//{*}text")]
    assert "W" * 20 + "…" in captions and "M" * 32 + "…" in captions
    page.keyboard.press("Escape")
    return svg.find(".//{*}image").get("href")


def inspect_collection(page, title, fill):
    expect(page.locator("#tee")).to_be_enabled()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    covers = {inspect_product(page, product, title, fill) for product in PRODUCTS}
    assert len(covers) == 1
    return covers.pop()


def snapshot(page, product):
    image = page.locator(f"#{product} img")
    return image.evaluate("img => fetch(img.src).then(r => r.text())").encode()


def collection(page):
    return {product: snapshot(page, product) for product in PRODUCTS}


def checkout(page, url):
    page.goto(url)
    download = page.get_by_role("button", name="Download ZIP")
    rows = page.locator("#cart li")
    expect(download).to_be_disabled()
    expect(page.get_by_text("Your cart is empty.")).to_be_visible()
    for path in ("/cart/tee/ink", "/cart/tee/ink.png", "/remove/1", "/download", "/download/png"):
        assert page.request.post(url + path, headers={"Origin": "https://example.org"}).status == 403
    for path in ("/cart/tee/unknown", "/cart/unknown/ink", "/cart/tee/ink.gif",
                 "/remove/1", "/download/gif"):
        assert page.request.post(url + path, headers={"Origin": url}).status == 404
    assert page.request.post(url + "/download", headers={"Origin": url}).status == 409

    add = page.get_by_role("button", name="Add tee")
    expect(add).to_be_enabled()
    switch(page, "shop", "svg")
    tee_svg = snapshot(page, "tee")
    page.locator("#tee").click()
    expect(page.locator("#item-mode input[value=svg]")).to_be_checked()
    switch(page, "item", "png")
    tee_png = png_snapshot(page, "tee")
    download_item(page, "tee", "ink", "png", tee_png)
    page.keyboard.press("Escape")
    expect(page.locator("#shop-mode input:checked")).to_have_count(0)
    add.click()
    add.click()
    expect(rows).to_have_count(2)
    expect(rows.first).to_contain_text("PNG")
    switch(page, "shop", "svg")
    assert snapshot(page, "tee") == tee_svg
    artist = '../"A" <img src=x> & Ω'
    page.get_by_label("Artist", exact=True).fill(artist)
    page.get_by_label("Album", exact=True).fill("CON")
    page.locator('input[type=file]').set_input_files("tests/cover.png")
    page.get_by_role("button", name="Apply design").click()
    expect(page.locator("#collection")).to_have_text(artist + " — CON")
    page.get_by_label("Forest", exact=True).check()
    add_print = page.get_by_role("button", name="Add poster")
    expect(add_print).to_be_enabled()
    poster_svg = snapshot(page, "poster")
    forest_tee = snapshot(page, "tee")
    page.locator("#poster").click()
    switch(page, "item", "png")
    poster_png = png_snapshot(page, "poster")
    page.keyboard.press("Escape")
    expect(page.locator("#shop-mode input:checked")).to_have_count(0)
    assert snapshot(page, "tee") == forest_tee
    page.locator("#poster").click()
    expect(page.locator("#item-mode input[value=png]")).to_be_checked()
    switch(page, "item", "svg")
    download_item(page, "poster", "forest", "svg", poster_svg)
    page.keyboard.press("Escape")
    add_print.click()
    expect(rows).to_have_count(3)
    expect(rows.last).to_contain_text(artist)
    expect(rows.last).to_contain_text("SVG")
    page.reload()
    expect(rows).to_have_count(3)
    rows.first.get_by_role("button", name="Remove").click()
    expect(rows).to_have_count(2)
    # Overriding the whole ZIP must preserve each original design, color and saved format.
    formats = page.locator("#zip-format")
    expect(formats).to_have_value("")
    for mode in ("png", "svg", ""):
        formats.select_option(mode)
        with page.expect_download() as event:
            download.click()
        assert event.value.suggested_filename == "spotibuy.zip"
        with ZipFile(event.value.path()) as archive:
            tee = "item-2." + (mode or "png")
            poster = "item-3." + (mode or "svg")
            assert sorted(archive.namelist()) == [tee, poster, "manifest.json"]
            assert json.loads(archive.read("manifest.json")) == [
                {"file": tee, "product": "tee", "color": "ink",
                 "design": "Night Transit — Last Train"},
                {"file": poster, "product": "poster", "color": "forest",
                 "design": artist + " — CON"},
            ]
            assert archive.read(tee) == (tee_svg if mode == "svg" else tee_png)
            assert archive.read(poster) == (poster_png if mode == "png" else poster_svg)
    for count in (1, 0):
        rows.first.get_by_role("button", name="Remove").click()
        expect(rows).to_have_count(count)
    expect(download).to_be_disabled()


def lookup(page, url):
    page.goto(url)
    endpoint = url + "/spotify"
    assert page.request.post(endpoint, headers={"Origin": "https://example.org"}).status == 403
    assert page.request.post(endpoint, headers={"Origin": url},
                             data="https://open.spotify.com/album/bad").status == 400

    add = page.get_by_role("button", name="Add tee")
    expect(add).to_be_enabled()
    switch(page, "shop", "svg")
    demo = collection(page)
    add.click()
    rows = page.locator("#cart li")
    expect(rows).to_have_count(1)
    artist = page.get_by_label("Artist", exact=True)
    album = page.get_by_label("Album", exact=True)
    artist.fill("My draft artist")
    album.fill("My draft album")

    link = "https://open.spotify.com/album/0123456789ABCDEFGHIJKL"
    cover = Path("tests/cover.png").read_bytes()
    image = "data:image/png;base64," + base64.b64encode(cover).decode()
    record = {"url": link, "name": "<em>Unreleased</em>", "artists": ["A & B", "C"], "image": image}
    page.get_by_label("Spotify album link").fill(link + "?si=test")
    submit = page.get_by_role("button", name="Look up album")
    submit.click()
    expect(page.locator("#spotify-status")).to_contain_text("Spotify lookup is off")
    page.route(endpoint, lambda route: route.fulfill(json=record))
    with page.expect_request(endpoint) as request:
        submit.click()
    assert request.value.method == "POST" and request.value.post_data == link + "?si=test"
    reference = page.locator("#reference")
    expect(reference).to_have_attribute("href", link)
    expect(reference).to_contain_text("Listen on Spotify")
    expect(reference).to_contain_text(record["name"])
    expect(reference).to_contain_text("A & B, C")
    art = page.locator("#album-art")
    expect(art).to_have_attribute("src", image)
    expect(art).to_be_visible()
    art.evaluate("img => img.decode()")
    expect(artist).to_have_value("My draft artist")
    expect(album).to_have_value("My draft album")
    assert collection(page) == demo
    use = page.get_by_role("button", name="Use this album")
    with page.expect_request(url + "/design") as upload:
        use.click()
    assert upload.value.post_data_buffer == cover
    title = "A & B, C — <em>Unreleased</em>"
    expect(page.locator("#collection")).to_have_text(title)
    expect(artist).to_have_value("A & B, C")
    expect(album).to_have_value(record["name"])
    imported = collection(page)
    for count, (product, svg) in enumerate(imported.items(), 2):
        root = ElementTree.fromstring(svg)
        assert root.find("{*}title").text == f"{title} — {PRODUCTS[product]}"
        assert root.find(".//{*}image").get("href").startswith("data:image/png;base64,")
        page.locator(f'[data-add="{product}"]').click()
        expect(rows).to_have_count(count)
        expect(rows.last).to_contain_text(PRODUCTS[product])

    record.update(name="No cover", image=None)
    submit.click()
    expect(reference).to_contain_text("No cover")
    expect(art).to_be_hidden()
    expect(use).to_be_hidden()
    message = "Spotify rate limit reached. Try again later."
    page.route(endpoint, lambda route: route.fulfill(status=429, body=message))
    submit.click()
    expect(page.locator("#spotify-status")).to_have_text(message)
    expect(rows).to_have_count(1 + len(PRODUCTS))
    expect(page.locator("#collection")).to_have_text(title)
    assert collection(page) == imported
    with page.expect_download() as event:
        page.get_by_role("button", name="Download ZIP").click()
    with ZipFile(event.value.path()) as archive:
        expected = [("tee", demo["tee"]), *imported.items()]
        manifest = []
        for i, (product, preview) in enumerate(expected, 1):
            filename = f"item-{i}.svg"
            assert archive.read(filename) == preview
            manifest.append({"file": filename, "product": product, "color": "ink",
                             "design": "Night Transit — Last Train" if i == 1 else title})
        assert len(archive.namelist()) == len(expected) + 1
        assert json.loads(archive.read("manifest.json")) == manifest


def exercise(page, url):
    uploads = []
    page.on("request", lambda req: uploads.append(req.url) if req.method == "POST" else None)
    page.goto(url)
    expect(page.locator("#collection")).to_have_text("Night Transit — Last Train")
    expect(page.locator("#shop-mode input[value=png]")).to_be_checked()
    assert len({png_snapshot(page, product) for product in PRODUCTS}) == len(PRODUCTS)
    switch(page, "shop", "svg")
    assert page.request.post(url + "/design", headers={"Origin": "https://example.org"}).status == 403
    assert page.request.get(url + "/tee/unknown").status == 404
    assert page.request.get(url + "/tee/ink.gif").status == 404
    artist, album = "W" * 128, "M" * 128
    title = f"{artist} — {album}"
    page.get_by_label("Artist", exact=True).fill(artist)
    page.get_by_label("Album", exact=True).fill(album)
    cover = page.locator('input[type=file]')
    cover.set_input_files("tests/cover.png")
    apply = page.get_by_role("button", name="Apply design")
    apply.click()
    expect(page.locator("#collection")).to_have_text(title)
    art = inspect_collection(page, title, "#20212b")
    assert art.startswith("data:image/png;base64,")

    page.set_viewport_size({"width": 390, "height": 844})
    page.get_by_label("Forest", exact=True).check()
    assert inspect_collection(page, title, "#214c40") == art
    assert uploads == [url + "/design"]
    forest = collection(page)
    page.get_by_label("Artist", exact=True).fill("Rejected artist")
    cover.set_input_files({"name": "bad.png", "mimeType": "image/png", "buffer": b"invalid"})
    apply.click()
    expect(page.get_by_role("alert")).to_have_text("expected a PNG or JPEG cover")
    assert collection(page) == forest
    # Force a new render to check the server kept the design too.
    page.get_by_label("Wine", exact=True).check()
    assert inspect_collection(page, title, "#672838") == art
    assert uploads == [url + "/design"] * 2


def run(test):
    binary = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug" / "spotibuy"
    env = os.environ.copy()
    env.pop("SPOTIFY_CLIENT_ID", None)
    env.pop("SPOTIFY_CLIENT_SECRET", None)
    with subprocess.Popen([binary, "shop"], env=env, stdout=subprocess.PIPE, text=True) as server:
        try:
            address = server.stdout.readline().strip()
            assert address.startswith("http://127.0.0.1:")
            with sync_playwright() as pw:
                browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
                test(browser.new_page(viewport={"width": 1440, "height": 1100}), address)
                browser.close()
        finally:
            server.terminate()


if __name__ == "__main__":
    run(exercise)
    run(checkout)
    run(lookup)
