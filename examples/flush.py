#!/usr/bin/env python3
import json
import sys
import time

def emit(event):
    sys.stdout.write(json.dumps(event, ensure_ascii=False, separators=(",", ":")) + "\n")
    sys.stdout.flush()

emit({"type": "schema", "version": "0.1"})
time.sleep(0.4)
emit({"type": "summary", "status": "success", "message": "flush ok"})
