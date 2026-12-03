exec(open("/tmp/ux8-harness.py").read())
start_provider()
try:
 start("modes",size="120x36");C.wait("wizard.start")
 for door,count in [("build",10),("break",9)]:
  if door=="break":C.send("Down")
  C.send("Enter");C.wait("wizard.modes");C.audit(door+"-menu")
  for i in range(count):
   C.send("Enter");C.wait("wizard.input");mode=C.state()["mode"].strip("$");C.audit(mode+"-input");C.paste("Synthetic offline material");C.send("Enter");C.wait("wizard.participants");C.audit(mode+"-participants");C.send("Escape");C.send("C-u");C.send("Escape");C.wait("wizard.modes");C.send("Down")
  C.send("Escape");C.wait("wizard.start")
except Exception as e:(OUT/"modes-error.txt").write_text(repr(e));print(e)
finally:C.close();P.close()
