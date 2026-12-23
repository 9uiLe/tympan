#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' '{"type":"schema","version":"0.1"}'
sleep 0.4
printf '%s\n' '{"type":"summary","status":"success","message":"flush ok"}'
