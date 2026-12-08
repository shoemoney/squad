exec(open("/tmp/ux8-harness.py").read())
start_provider()
try:
 start("controls");C.wait("wizard.start");C.send("F1");C.shot("help");footer=C.text().splitlines()[-2:];controls=visible_controls(" ".join(footer))
 def reopen():
  if C.state().get("surface")=="help":C.send("Escape")
  C.send("F1");return C.text()
 rows=help_contract(C.send,C.text,controls,reopen);(OUT/"help-contract.json").write_text(json.dumps(rows,indent=2));C.send("Escape");C.send("Escape");C.command("/theme");C.shot("theme-picker");C.send("Down");C.shot("theme-preview");C.send("Escape");C.send("C-c");C.shot("exit")
except Exception as e:(OUT/"controls-error.txt").write_text(repr(e))
finally:C.close();P.close()
