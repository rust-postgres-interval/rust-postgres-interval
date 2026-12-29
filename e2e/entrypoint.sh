#!/bin/sh
# Runs every feature combination, even after one of them fails.
status=0
for features in none postgres chrono postgres,chrono; do
    "/e2e/$features" "$features" || status=1
done
exit "$status"
