"""Run against the built Linux app in a disposable XDG profile."""
import json, os, signal, socket, sqlite3, subprocess, tempfile, time
from pathlib import Path
from urllib.request import Request, urlopen
from urllib.error import HTTPError
import csv
from datetime import date
import zipfile
from xml.etree import ElementTree as ET

# In either fixture year January 1 falls on Wednesday.
year = 2031 if date.today().year in (2024, 2025) else 2025
monday = f"{year-1}-12-30"
sunday = f"{year}-01-05"
binary = Path("src-tauri/target/debug/stundenbuch").resolve()

def session(root, phase):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    env = dict(os.environ, TAURI_WEBVIEW_AUTOMATION="true",
               GTK_MODULES=root+"/chooser.so", TEST_CHOICE=root+"/choice", XDG_DATA_HOME=root, XDG_CACHE_HOME=root, XDG_CONFIG_HOME=root,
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
            fill("dialog input",["Test","Muster","Testweg 1, 12345 Teststadt"])
            click("Speichern")
            wait("document.querySelector('.row input')")
            fill(".row input",["07:00","16:00","60"])
            click("Alle Stunden speichern")
            wait("document.body.innerText.includes('Alle Stunden gespeichert')")
            click("Mitarbeiter")
            click("＋ Mitarbeiter anlegen")
            wait("document.querySelector('#first')")
            fill("dialog input",["Jörg","Müller",""])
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
        if phase==3:
            click("Korrekturen")
            wait("document.body.innerText.includes('Keine Korrekturen')")
            click("Schließen")
            click("Standardzeit")
            wait("document.querySelector('dialog input')?.value==='08:00'")
            click("Schließen")
            choice = Path(root,"choice")
            template = Path(root,"Vorlage.csv")
            choice.write_text(str(template))
            click("CSV-Vorlage herunterladen")
            wait("document.body.innerText.includes('Vorlage gespeichert')")
            header = template.read_text(encoding="utf-8-sig")
            assert header.strip()=="Tag;Nachname;Vorname;Adresse;Beginn;Ende;Pause (Min.);Mitarbeiter-ID"
            template.write_text(header+f"2040-01-02;Muster;Test;Testweg 1, 12345 Teststadt;07:00;16:00;60;1\n{monday};Muster;Test;;07:00;16:00;60;1\n{sunday};Müller;Jörg;;07:00;15:00;90;2\n")
            click("CSV importieren")
            click("CSV auswählen")
            wait("document.body.innerText.includes('Zeile 4')")
            click("Abbrechen")
            click("CSV importieren")
            click("CSV auswählen")
            click("Ignorieren")
            wait("document.body.innerText.includes('1 ignoriert')")
            click("CSV auswählen")
            wait("document.body.innerText.includes('2 identisch')")
            click("Überschreiben")
            wait("document.body.innerText.includes('1 überschrieben')")
            click("Schließen")
        if phase==4:
            click("CSV importieren")
            click("CSV auswählen")
            wait("document.body.innerText.includes('3 identisch')")
            click("Import bestätigen")
            wait("document.body.innerText.includes('Import abgeschlossen')")
            click("Schließen")
        if phase==2:
            click("Auswertungen")
            wait("document.querySelector('.summary strong')?.innerText==='8:00 Std.'")
            def choose(index,value):
                js(f"const s=document.querySelectorAll('fieldset select')[{index}];s.value='{value}';s.dispatchEvent(new Event('change',{{bubbles:true}}))")
            choose(0,"week")
            fill("fieldset input",[f"{year}-01-01"])
            wait("document.querySelector('.summary strong')?.innerText==='15:30 Std.'")
            choose(1,"2")
            wait("document.querySelector('.summary strong')?.innerText==='7:30 Std.'")
            wait(f"document.querySelector('tbody')?.innerText.includes('05.01.{year}')")
            choice = Path(root,"choice")
            choice.write_text("")
            click("CSV exportieren")
            wait("document.body.innerText.includes('Export abgebrochen')")
            assert not list(folder.iterdir())
            for label,ext in [("CSV","csv"),("Excel","xlsx")]:
                choice.write_text(str(folder/f"Eigener Name.{ext}"))
                click(label+" exportieren")
                wait(f"document.body.innerText.includes('Eigener Name.{ext}')")
            click("Stundenerfassung")
            wait("document.querySelector('.row input')")
            click("›")
            wait("document.querySelector('.row input')?.value===''")
            click("Vortag übernehmen")
            wait("document.querySelector('.row input')?.value==='07:00'")
            click("Standardzeit")
            wait("document.querySelector('dialog input')")
            fill("dialog input",["08:00","16:00","30"])
            click("Vorlage speichern und anwenden")
            wait("document.querySelectorAll('.row input')[3]?.value==='08:00'")
            assert js("return document.querySelector('.row input').value")=="07:00"
            click("Heute")
            click("Verwerfen")
            wait("document.querySelectorAll('.row input')[3]?.value===''")
            choice.write_text(str(folder/"Test.stundenbuch"))
            click("Sicherung")
            click("Sicherung erstellen")
            wait("document.body.innerText.includes('Sicherung gespeichert')")
            click("Schließen")
            fill(".row input",["07:00","15:00","60","","",""])
            click("Alle Stunden speichern")
            wait("document.body.innerText.includes('Alle Stunden gespeichert')")
            click("Korrekturen")
            wait("document.body.innerText.includes('Vorher 07:00–16:00') && document.body.innerText.includes('Danach 07:00–15:00')")
            click("Schließen")
            click("Sicherung")
            click("Sicherung öffnen")
            wait("document.body.innerText.includes('Daten ersetzen')")
            click("Abbrechen")
            click("Sicherung öffnen")
            click("Daten ersetzen")
            wait("document.body.innerText.includes('Wiederherstellung abgeschlossen')")
            click("Schließen")
            wait("document.body.innerText.includes('8:00 Std.')")
            assert len(list(Path(root,"de.stundenbuch.desktop","Sicherungen").glob("*.stundenbuch")))==1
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
    Path(root,"user-dirs.dirs").write_text(f'XDG_DOWNLOAD_DIR="{root}/Downloads"\n')
    folder=Path(root,"Auswahl")
    folder.mkdir()
    flags=subprocess.check_output(["pkg-config","--cflags","--libs","gtk+-3.0"],text=True).split()
    subprocess.run(["cc","-shared","-fPIC","tests/dialogs.c","-o",root+"/chooser.so",*flags],check=True)
    for phase in (1,2,3,4):
        session(root,phase)
        path=Path(root)/"de.stundenbuch.desktop/stundenbuch.sqlite3"
        assert path.exists()
        db=sqlite3.connect(path)
        assert db.execute("SELECT address FROM employees ORDER BY id").fetchall()==[("Testweg 1, 12345 Teststadt",),(None,)]
        assert db.execute("SELECT COUNT(*) FROM employees").fetchone()==(2,)
        if phase==1:
            assert db.execute("SELECT start_time,end_time,break_minutes FROM time_entries").fetchall()==[(420,960,60)]
            db.executemany("INSERT INTO time_entries(employee_id,work_date,start_time,end_time,break_minutes) VALUES(?,?,420,960,?)",
                           [(1,monday,60),(2,sunday,90),(2,f"{year}-01-06",0)])
            db.commit()
        elif phase>=3:
            assert db.execute("SELECT count(*) FROM time_entries").fetchone()==(5,)
            assert db.execute("SELECT old_end,new_end FROM corrections").fetchall()==[(960,900)]
        else:
            assert db.execute("SELECT count(*) FROM time_entries").fetchone()==(4,)
        db.close()
    with next(folder.glob("*.csv")).open(encoding="utf-8-sig",newline="") as file:
        header,row=csv.reader(file,delimiter=";")
    assert row==[sunday,"2","Jörg Müller","Nein","07:00","16:00","90","450","7:30"]
    with zipfile.ZipFile(next(folder.glob("*.xlsx"))) as book:
        assert book.testzip() is None
        strings=[s.findtext("{*}t") for s in ET.fromstring(book.read("xl/sharedStrings.xml"))]
        sheet=ET.fromstring(book.read("xl/worksheets/sheet1.xml"))
        def value(cell):
            v=cell.findtext("{*}v")
            return strings[int(v)] if cell.get("t")=="s" else v
        titles,values=[[value(c) for c in r] for r in sheet.findall(".//{*}row")]
        assert titles==header and values[:8]==row[:8] and float(values[8])*1440==450
    print("Filtered CSV and XLSX PASS")
