"""Bilder zu 40332, Fenster 1280 x 720. SolidCraft mit Steuerkanal auf Port 48231 starten, neuer leerer
Entwurf. SOLIDCRAFT_CONTROL_TOKEN muss in beiden Prozessen gleich gesetzt sein.
Aufruf: python3 bilder.py <absoluter Zielordner>"""
import json, os, socket, sys, time
OUT = sys.argv[1]
f = socket.create_connection(("127.0.0.1", 48231), timeout=60).makefile("rw")
n = 0
def c(method, **params):
    global n
    n += 1
    request = {"id": n, "method": method, "params": params}
    if n == 1:
        request["token"] = os.environ["SOLIDCRAFT_CONTROL_TOKEN"]
    f.write(json.dumps(request) + "\n")
    f.flush()
    while True:
        reply = json.loads(f.readline())
        if reply.get("id") == n:
            break
    if reply.get("error"):
        print("Fehler", method, params, reply["error"])
    return reply.get("result")
def x(command, **params):
    r = c("engine.execute", command=command, params=params) or {}
    return r.get("result", r)
def shot(name):
    time.sleep(0.8)
    c("ui.screenshot", path=os.path.join(OUT, name + ".png"))
c("ui.resize", width=1280, height=720)
c("ui.prefs", usage_statistics=False, language="en")
time.sleep(1)
x("sketch.create", plane="XY", name="Panel")
x("sketch.rectangle.two_point", p0=[0, 0], p1=[80, 50])
x("sketch.finish")
c("ui.view", view="top")
c("ui.view", view="fit")
time.sleep(1.5)
x("solid.cell_grid", sketch="Panel", profiles=[0], size="-6 mm", depth="2 mm")  # wird mit Absicht abgelehnt
time.sleep(1)
shot("1-message")
c("ui.messages", clear=True)
x("solid.box", body_name="Plate", corner=[0, 0, 0], length=100, width=80, height=20, operation="new")
x("drawing.create")
view = x("drawing.view.base", sheet="Sheet 1", scale="1:2", position_mm=[140, 180])["view"]
dimension = x("drawing.dimension.add", view=view, kind={"length": {"edge": [50, 0, 20]}})["dimension"]
x("drawing.dimension.edit", dimension=dimension, set={"offset_mm": -12.5, "tolerance": {"upper": -0.1, "lower": -0.25}})
time.sleep(2)
c("ui.click", x=129, y=399)  # Zeile "Dimension 1" im Browser
time.sleep(1.5)
c("ui.move", x=640, y=170)
shot("2-panel")
