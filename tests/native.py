"""Run against the built Linux app in a disposable XDG profile."""
import json, os, signal, socket, sqlite3, subprocess, tempfile, time
from pathlib import Path
from urllib.request import Request, urlopen
from urllib.error import HTTPError

binary = Path("src-tauri/target/debug/stundenbuch").resolve()

def session(root, phase):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    env = dict(os.environ, TAURI_WEBVIEW_AUTOMATION="true",
               XDG_DATA_HOME=root, XDG_CACHE_HOME=root, XDG_CONFIG_HOME=root,
               no_proxy="localhost,127.0.0.1", http_proxy="http://127.0.0.1:1", https_proxy="http://127.0.0.1:1")
    driver = subprocess.Popen(["WebKitWebDriver", "-p", str(port)], env=env, start_new_session=True)
    def post(path, data):
        req = Request(f"http://127.0.0.1:{port}/session"+path,json.dumps(data).encode(),{"Content-Type":"application/json"})
        try:
            with urlopen(req, timeout=20) as res:
                return json.load(res)["value"]
        except HTTPError as err:
            raise RuntimeError(err.read()) from err
    try:
        for _ in range(60):
            try:
                with socket.create_connection(("127.0.0.1",port),.2): break
            except OSError: time.sleep(.05)
        sid = post("",{"capabilities":{"alwaysMatch":{"webkitgtk:browserOptions":{"binary":str(binary)}}}})["sessionId"]
        def js(script):
            return post("/"+sid+"/execute/sync",{"script":script,"args":[]})
        def wait(expr):
            for _ in range(100):
                if js("return "+expr): return
                time.sleep(.08)
            raise AssertionError((expr,js("return document.body.innerText")))
        def click(text):
            wait(f"Array.from(document.querySelectorAll('button')).some(b=>b.innerText==='{text}'&&!b.disabled)")
            js(f"Array.from(document.querySelectorAll('button')).find(b=>b.innerText==='{text}').click()")
        def fill(selector, values):
            js(f"document.querySelectorAll('{selector}').forEach((el,i)=>{{el.value={json.dumps(values)}[i];el.dispatchEvent(new Event('input',{{bubbles:true}}))}})")
        if phase==1:
            click("Ersten Mitarbeiter anlegen")
            wait("document.querySelector('#first')")
            fill("dialog input",["Test","Muster"])
            click("Speichern")
            wait("document.querySelector('.row input')")
            fill(".row input",["07:00","16:00","60"])
            click("Alle Stunden speichern")
            wait("document.body.innerText.includes('Alle Stunden gespeichert')")
            click("Mitarbeiter")
            click("＋ Mitarbeiter anlegen")
            wait("document.querySelector('#first')")
            fill("dialog input",["Jörg","Müller"])
            lock=sqlite3.connect(Path(root)/"de.stundenbuch.desktop/stundenbuch.sqlite3")
            try:
                lock.execute("BEGIN IMMEDIATE")
                click("Speichern")
                wait("document.querySelector('dialog [role=alert]')?.innerText.includes('belegt')")
                assert js("return document.querySelector('#last').value")=="Müller"
            finally:
                lock.close()
            click("Speichern")
            wait("document.querySelector('.person') && document.body.innerText.includes('Jörg Müller')")
            click("Stundenerfassung")
        wait("document.querySelectorAll('.row input').length===6 && document.body.innerText.includes('Jörg Müller')")
        wait("document.body.innerText.includes('Test Muster') && document.body.innerText.includes('8:00 Std.')")
        assert js("return Array.from(document.querySelectorAll('.row input'),e=>e.value)")==["07:00","16:00","60","","",""]
        print("Native phase",phase,"PASS")
        with urlopen(Request(f"http://127.0.0.1:{port}/session/{sid}",method="DELETE"),timeout=10): pass
    finally:
        # A failed session can leave the app alive with a deleted database.
        try:
            os.killpg(driver.pid, signal.SIGTERM)
            driver.wait(timeout=3)
            for _ in range(40):
                os.killpg(driver.pid, 0)
                time.sleep(.05)
            os.killpg(driver.pid, signal.SIGKILL)
        except subprocess.TimeoutExpired:
            os.killpg(driver.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        driver.wait(timeout=5)

with tempfile.TemporaryDirectory() as root:
    for phase in (1,2):
        session(root,phase)
        path=Path(root)/"de.stundenbuch.desktop/stundenbuch.sqlite3"
        assert path.exists()
        db=sqlite3.connect(path)
        assert db.execute("SELECT COUNT(*) FROM employees").fetchone()==(2,)
        assert db.execute("SELECT start_time,end_time,break_minutes FROM time_entries").fetchall()==[(420,960,60)]
        db.close()
