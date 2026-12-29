---
name: no-root-on-hosts
description: "agents never run root actions on real hosts"
metadata:
  node_type: memory
  type: feedback
---

No sudo, no switch-to-configuration and no system service restarts on real hosts without the owner's word.
