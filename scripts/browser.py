"""Browser regression and documentation capture. Run at repository root after building web/pkg."""
import functools
import http.server
import os
from pathlib import Path
import threading
from playwright.sync_api import sync_playwright

class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self,*args): pass

server=http.server.ThreadingHTTPServer(("127.0.0.1",0),functools.partial(Handler,directory="web"))
threading.Thread(target=server.serve_forever,daemon=True).start()
with sync_playwright() as api:
    browser=api.chromium.launch(channel=os.getenv("BROWSER","chrome"))
    page=browser.new_page(viewport={"width":1440,"height":1024},reduced_motion="reduce")
    page.set_default_timeout(7000)
    errors=[]
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.on("console",lambda m:print(m.text) if m.type=="error" else None)
    def shot(name):
        if os.environ.get("CAPTURE"):
            Path("assets").mkdir(exist_ok=True)
            page.screenshot(path="assets/"+name+".png",full_page=True)
    def click(sel): page.locator(sel).first.click()
    def tab(name): click('[data-tab="'+name+'"]')
    page.goto(os.environ.get("LIVE_DEMO","http://127.0.0.1:"+str(server.server_port)))
    page.wait_for_selector(".bars button")
    assert page.locator(".metric").count()==5
    shot("dashboard")
    click("#theme")
    shot("light")
    page.select_option("#chart select","Rule size")
    assert "Declarations per rule" in page.inner_text("#chart")
    click("#theme")
    tab("Tokens")
    shot("tokens")
    tab("Insights")
    shot("insights")
    tab("Properties")
    click(".item")
    tab("Overview")
    page.set_viewport_size({"width":390,"height":844})
    assert page.evaluate("document.body.scrollWidth <= innerWidth")
    shot("mobile")
    page.set_viewport_size({"width":1440,"height":1024})
    click("#save")
    click("#new")
    page.fill("#paste","button { color: teal; color: teal } #hero > .text { font: 16px Inter }")
    click("#entry button")
    page.wait_for_selector("#name:text-is('Pasted CSS')")
    assert page.locator(".metric b").first.inner_text()=="2"
    click("#history")
    click("[data-diff]")
    assert "vs stylescope.css" in page.inner_text("#compare")
    for fmt in ("JSON","CSV","HTML"):
        click("#export")
        with page.expect_download() as download:
            page.get_by_role("button",name=fmt,exact=True).click()
        assert download.value.path().stat().st_size>30
    click("#new")
    click('[data-mode="upload"]')
    page.set_input_files("#upload input","tests/fixtures/upstream.css")
    click("#entry button")
    page.wait_for_selector("#name:text-is('upstream.css')")
    assert page.locator(".metric b").first.inner_text()=="12"
    tab("Selectors")
    shot("selectors")
    page.evaluate("""() => {
        const dt=new DataTransfer();
        dt.items.add(new File(['a{color:#fed}'],'dropped.css',{type:'text/css'}));
        window.dispatchEvent(new DragEvent('drop',{dataTransfer:dt}));
    }""")
    page.wait_for_selector("#name:text-is('dropped.css')")
    click("#new")
    click('[data-mode="url"]')
    page.fill("#url input","https://127.0.0.1/no.css")
    click("#entry button")
    page.wait_for_selector("#problem:not(:empty)")
    assert "public HTTPS" in page.inner_text("#problem")
    click("#input [data-close]")
    click("#history")
    click("[data-open]")
    page.wait_for_selector("#name:text-is('stylescope.css')")
    if os.environ.get("REMOTE_CSS"):
        click("#new")
        click('[data-mode="url"]')
        page.fill("#url input",os.environ["REMOTE_CSS"])
        click("#entry button")
        page.wait_for_selector("#input",state="hidden",timeout=16000)
        page.wait_for_selector("#name:text-is('cdn.jsdelivr.net')")
        assert page.locator(".metric b").first.inner_text()=="170"
    assert not errors,errors
    print("Browser checks passed",browser.version)
    browser.close()
server.shutdown()
