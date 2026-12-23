#!/usr/bin/env node
"use strict";

function emit(event) {
  process.stdout.write(JSON.stringify(event) + "\n");
}

emit({ type: "schema", version: "0.1" });
setTimeout(() => {
  emit({ type: "summary", status: "success", message: "flush ok" });
}, 400);
