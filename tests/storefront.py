"""Run after cargo build --locked. Requires Python Playwright and Chromium."""

import os
import shutil
import subprocess
from pathlib import Path
from xml.etree import ElementTree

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


if __name__ == "__main__":
    binary = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug" / "spotibuy"
    with subprocess.Popen([binary, "shop"], stdout=subprocess.PIPE, text=True) as server:
        try:
            address = server.stdout.readline().strip()
            assert address.startswith("http://127.0.0.1:")
            with sync_playwright() as pw:
                browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
                exercise(browser.new_page(viewport={"width": 1440, "height": 1000}), address)
                browser.close()
        finally:
            server.terminate()
