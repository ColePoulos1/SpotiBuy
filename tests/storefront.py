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


def inspect_product(page, product, color):
    card = page.locator(f"#{product}")
    card.click()
    dialog = page.get_by_role("dialog")
    preview = dialog.locator("img")
    expect(preview).to_be_visible()
    expect(preview).to_have_attribute("src", card.locator("img").get_attribute("src"))
    preview.evaluate("img => img.decode()")
    assert preview.bounding_box()["width"] > card.locator("img").bounding_box()["width"]
    svg = ElementTree.fromstring(preview.evaluate("img => fetch(img.src).then(r => r.text())"))
    assert svg.find("{*}title").text == "Tidal Hours — Below the Horizon — " + (
        "Tour tee" if product == "tee" else "Art print"
    )
    assert svg[2].get("fill") == color
    page.keyboard.press("Escape")
    return svg.find(".//{*}image").get("href")


def snapshot(page, product):
    image = page.locator(f"#{product} img")
    return image.evaluate("img => fetch(img.src).then(r => r.text())").encode()


def checkout(page, url):
    page.goto(url)
    download = page.get_by_role("button", name="Download ZIP")
    rows = page.locator("#cart li")
    expect(download).to_be_disabled()
    expect(page.get_by_text("Your cart is empty.")).to_be_visible()
    for path in ("/cart/tee/ink", "/remove/1", "/download"):
        assert page.request.post(url + path, headers={"Origin": "https://example.org"}).status == 403
    for path in ("/cart/tee/unknown", "/cart/unknown/ink", "/remove/1"):
        assert page.request.post(url + path, headers={"Origin": url}).status == 404
    assert page.request.post(url + "/download", headers={"Origin": url}).status == 409

    add = page.get_by_role("button", name="Add tee")
    expect(add).to_be_enabled()
    tee = snapshot(page, "tee")
    add.click()
    add.click()
    expect(rows).to_have_count(2)
    artist = '../"A" <img src=x> & Ω'
    page.get_by_label("Artist", exact=True).fill(artist)
    page.get_by_label("Album", exact=True).fill("CON")
    page.locator('input[type=file]').set_input_files("tests/cover.png")
    page.get_by_role("button", name="Apply design").click()
    expect(page.locator("#collection")).to_have_text(artist + " — CON")
    page.get_by_label("Forest", exact=True).check()
    add_print = page.get_by_role("button", name="Add poster")
    expect(add_print).to_be_enabled()
    poster = snapshot(page, "poster")
    add_print.click()
    expect(rows).to_have_count(3)
    expect(rows.last).to_contain_text(artist)
    page.reload()
    expect(rows).to_have_count(3)
    rows.first.get_by_role("button", name="Remove").click()
    expect(rows).to_have_count(2)
    with page.expect_download() as event:
        download.click()
    assert event.value.suggested_filename == "spotibuy.zip"
    with ZipFile(event.value.path()) as archive:
        assert sorted(archive.namelist()) == ["item-2.svg", "item-3.svg", "manifest.json"]
        assert json.loads(archive.read("manifest.json")) == [
            {"file": "item-2.svg", "product": "tee", "color": "ink",
             "design": "Night Transit — Last Train"},
            {"file": "item-3.svg", "product": "poster", "color": "forest",
             "design": artist + " — CON"},
        ]
        assert archive.read("item-2.svg") == tee
        assert archive.read("item-3.svg") == poster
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
    tee = snapshot(page, "tee")
    poster = snapshot(page, "poster")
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
    assert snapshot(page, "tee") == tee and snapshot(page, "poster") == poster
    use = page.get_by_role("button", name="Use this album")
    with page.expect_request(url + "/design") as upload:
        use.click()
    assert upload.value.post_data_buffer == cover
    title = "A & B, C — <em>Unreleased</em>"
    expect(page.locator("#collection")).to_have_text(title)
    expect(artist).to_have_value("A & B, C")
    expect(album).to_have_value(record["name"])
    new_tee = snapshot(page, "tee")
    poster = snapshot(page, "poster")
    for svg in (new_tee, poster):
        root = ElementTree.fromstring(svg)
        assert root.find("{*}title").text.startswith(title + " — ")
        assert root.find(".//{*}image").get("href").startswith("data:image/png;base64,")
    page.get_by_role("button", name="Add poster").click()
    expect(rows).to_have_count(2)

    record.update(name="No cover", image=None)
    submit.click()
    expect(reference).to_contain_text("No cover")
    expect(art).to_be_hidden()
    expect(use).to_be_hidden()
    message = "Spotify rate limit reached. Try again later."
    page.route(endpoint, lambda route: route.fulfill(status=429, body=message))
    submit.click()
    expect(page.locator("#spotify-status")).to_have_text(message)
    expect(rows).to_have_count(2)
    expect(page.locator("#collection")).to_have_text(title)
    assert snapshot(page, "tee") == new_tee and snapshot(page, "poster") == poster
    with page.expect_download() as event:
        page.get_by_role("button", name="Download ZIP").click()
    with ZipFile(event.value.path()) as archive:
        assert sorted(archive.namelist()) == ["item-1.svg", "item-2.svg", "manifest.json"]
        assert archive.read("item-1.svg") == tee
        assert archive.read("item-2.svg") == poster
        assert json.loads(archive.read("manifest.json")) == [
            {"file": f"item-{i}.svg", "product": product, "color": "ink",
             "design": "Night Transit — Last Train" if i == 1 else title}
            for i, product in enumerate(("tee", "poster"), 1)
        ]


def exercise(page, url):
    uploads = []
    page.on("request", lambda req: uploads.append(req.url) if req.method == "POST" else None)
    page.goto(url)
    expect(page.locator("#collection")).to_have_text("Night Transit — Last Train")
    assert page.request.post(url + "/design", headers={"Origin": "https://example.org"}).status == 403
    assert page.request.get(url + "/tee/unknown").status == 404
    page.get_by_label("Artist", exact=True).fill("Tidal Hours")
    page.get_by_label("Album", exact=True).fill("Below the Horizon")
    cover = page.locator('input[type=file]')
    cover.set_input_files("tests/cover.png")
    apply = page.get_by_role("button", name="Apply design")
    apply.click()
    expect(page.locator("#collection")).to_contain_text("Below the Horizon")
    art = inspect_product(page, "tee", "#20212b")
    assert art.startswith("data:image/png;base64,")
    assert inspect_product(page, "poster", "#20212b") == art
    page.get_by_label("Forest", exact=True).check()
    assert inspect_product(page, "tee", "#214c40") == art
    assert uploads == [url + "/design"]
    page.get_by_label("Artist", exact=True).fill("Rejected artist")
    cover.set_input_files({"name": "bad.png", "mimeType": "image/png", "buffer": b"invalid"})
    apply.click()
    expect(page.get_by_role("alert")).to_have_text("expected a PNG or JPEG cover")
    assert inspect_product(page, "poster", "#214c40") == art
    # Force a new render to check the server kept the design too.
    page.get_by_label("Wine", exact=True).check()
    assert inspect_product(page, "tee", "#672838") == art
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
                test(browser.new_page(viewport={"width": 1440, "height": 1000}), address)
                browser.close()
        finally:
            server.terminate()


if __name__ == "__main__":
    run(exercise)
    run(checkout)
    run(lookup)
