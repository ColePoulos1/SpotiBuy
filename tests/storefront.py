"""Run after cargo build --locked. Requires Python Playwright and Chromium."""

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

    def snapshot(product):
        image = page.locator(f"#{product} img")
        return image.evaluate("img => fetch(img.src).then(r => r.text())").encode()

    add = page.get_by_role("button", name="Add tee")
    expect(add).to_be_enabled()
    tee = snapshot("tee")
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
    poster = snapshot("poster")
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
    with subprocess.Popen([binary, "shop"], stdout=subprocess.PIPE, text=True) as server:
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
