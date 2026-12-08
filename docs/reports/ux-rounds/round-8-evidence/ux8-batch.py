exec(open("/tmp/ux8-harness.py").read())
start_provider()
try:
 for size,theme in [("80x24","dark"),("120x36","light"),("80x24","mono")]:
  start("batch-"+theme,size=size,theme=theme);C.wait("wizard.start");C.audit("start")
  C.send("Enter");C.wait("wizard.modes");C.shot("build")
  C.send("Enter");C.wait("wizard.input");C.paste("Design a bounded offline queue");C.send("Enter");C.wait("wizard.participants");C.send("Enter");C.wait("decision.ready",45);C.shot("tournament")
  if theme=="dark":
   for label in ["attack","patch","nancy","prd"]:
    C.send("Enter");C.shot(label+"-first-enter");C.send("Enter");C.wait("decision.ready",45);C.shot(label+"-result")
   C.send("Escape");C.send("C-g");C.audit("expert");C.send("C-p");C.audit("palette");C.send("Escape");C.send("C-f");C.audit("search");C.send("Escape");C.send("F7");C.audit("details");C.send("Escape");C.resize(79,23);C.shot("too-small");C.resize(80,24);C.shot("restored-minimum")
  C.send("C-c");C.shot("quit")
except Exception as e:
 (OUT/"batch-error.txt").write_text(repr(e));print(e)
finally:
 if C:C.close()
 P.close()
