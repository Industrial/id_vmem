---
name: test-host-first
description: "anything run on a real host goes to the test host first"
metadata:
  node_type: memory
  type: feedback
  modified: 2026-11-27T18:35:00.917Z
---

Deploy to the test host (rook) before the workstation (bishop).

**Why:** rook is the hardening test host; bishop is the owner's daily machine.

**How to apply:** plans put rook steps before bishop steps; reboots stay the owner's ([[no-root-on-hosts]]).
