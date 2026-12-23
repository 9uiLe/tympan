#!/usr/bin/env bash
# External command whose raw lines are wrapped as text events.
printf '%s\n' 'external: hello'
printf '%s\n' 'external: "quoted" and \ slash'
