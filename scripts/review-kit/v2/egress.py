"""Fail-closed validation of an externally collected destination journal.

This validates evidence; it is NOT itself a collector or network sandbox.
"""
import ipaddress, json

def validate(records, allowed):
    if not records or records[0].get("kind")!="collector-ready":
        raise RuntimeError("No collector handshake; egress is unverified")
    seen=[]
    for row in records[1:]:
        address=ipaddress.ip_address(row["address"])
        destination=(str(address),int(row["port"]))
        if not address.is_loopback or destination not in allowed:
            raise RuntimeError("Forbidden destination: "+str(destination))
        seen.append(destination)
    return seen
