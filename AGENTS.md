Code map:
- L'agent doit garder à jour cette carte simple des fichiers à chaque création, suppression, renommage, déplacement ou modification.

.
├── .github
│   ├── assets
│   │   ├── architecture.png
│   │   ├── harness.png
│   │   ├── hero.png
│   │   ├── modes.png
│   │   ├── screenshot.png
│   │   └── swarm.png
│   └── workflows
│       ├── release.yml
│       └── security.yml
├── .gitignore
├── AGENTS.md
├── Cargo.lock
├── Cargo.toml
├── crates
│   ├── daedalus-anthropic
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── auth.rs
│   │       ├── client.rs
│   │       ├── lib.rs
│   │       ├── model_info.rs
│   │       ├── stream.rs
│   │       └── wire.rs
│   ├── daedalus-app
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── agent
│   │       │   ├── assistant_message.rs
│   │       │   ├── cancel.rs
│   │       │   ├── clean_context.rs
│   │       │   ├── compaction.rs
│   │       │   ├── context.rs
│   │       │   ├── events.rs
│   │       │   ├── history.rs
│   │       │   ├── mode.rs
│   │       │   ├── tests.rs
│   │       │   ├── tool_dispatch.rs
│   │       │   ├── tool_preflight.rs
│   │       │   ├── tool_summary.rs
│   │       │   └── turn.rs
│   │       ├── agent.rs
│   │       ├── bash.rs
│   │       ├── compact.rs
│   │       ├── edit.rs
│   │       ├── glob.rs
│   │       ├── grep.rs
│   │       ├── image.rs
│   │       ├── lib.rs
│   │       ├── mcp.rs
│   │       ├── memory_propose.rs
│   │       ├── playbook.rs
│   │       ├── powershell.rs
│   │       ├── question.rs
│   │       ├── read.rs
│   │       ├── ripgrep.rs
│   │       ├── skill.rs
│   │       ├── store.rs
│   │       ├── subagent.rs
│   │       ├── team
│   │       │   ├── agent_turns.rs
│   │       │   ├── context.rs
│   │       │   ├── descriptors.rs
│   │       │   ├── launch.rs
│   │       │   ├── live.rs
│   │       │   ├── messaging.rs
│   │       │   ├── model.rs
│   │       │   ├── render.rs
│   │       │   ├── session.rs
│   │       │   ├── status_stop.rs
│   │       │   ├── task_board.rs
│   │       │   └── tests.rs
│   │       ├── team.rs
│   │       ├── text.rs
│   │       ├── todo.rs
│   │       ├── tool_names.rs
│   │       ├── tool_run.rs
│   │       ├── trigger.rs
│   │       ├── web.rs
│   │       ├── workspace.rs
│   │       └── write.rs
│   ├── daedalus-core
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── error.rs
│   │       ├── lib.rs
│   │       ├── message.rs
│   │       ├── model.rs
│   │       ├── provider.rs
│   │       ├── stream.rs
│   │       └── tool.rs
│   ├── daedalus-google
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── auth.rs
│   │       ├── client.rs
│   │       ├── lib.rs
│   │       ├── model_info.rs
│   │       ├── stream.rs
│   │       └── wire.rs
│   ├── daedalus-kimi
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── auth.rs
│   │       ├── client.rs
│   │       ├── lib.rs
│   │       ├── model_info.rs
│   │       ├── stream.rs
│   │       └── wire.rs
│   ├── daedalus-mimo
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── auth.rs
│   │       ├── client.rs
│   │       ├── lib.rs
│   │       ├── model_info.rs
│   │       ├── stream.rs
│   │       └── wire.rs
│   ├── daedalus-openai
│   │   ├── Cargo.toml
│   │   └── src
│   │       ├── auth.rs
│   │       ├── client.rs
│   │       ├── lib.rs
│   │       ├── model_info.rs
│   │       ├── responses_stream.rs
│   │       ├── stream.rs
│   │       ├── websocket.rs
│   │       └── wire.rs
│   └── daedalus-openrouter
│       ├── Cargo.toml
│       └── src
│           ├── auth.rs
│           ├── client.rs
│           ├── lib.rs
│           ├── model_info.rs
│           ├── stream.rs
│           └── wire.rs
├── EDIT_TOOL_COMPARISON.md
├── index.html
├── LICENSE
├── New feature implementation.md
├── package-lock.json
├── package.json
├── README.md
├── refero-heroes
│   ├── errors.json
│   ├── metadata.json
│   └── screenshots
│       ├── 001-auros.png
│       ├── 002-gsap.png
│       ├── 003-your-workplace-has-the-answer-just-ask-dala-for-it.png
│       ├── 004-structured.png
│       ├── 005-jeton.png
│       ├── 006-air.png
│       ├── 007-reflect-notes.png
│       ├── 008-ditto.png
│       ├── 009-linear.png
│       └── 010-apple.png
├── remote
│   ├── package.json
│   ├── public
│   │   ├── app.js
│   │   ├── icons
│   │   │   └── icon.svg
│   │   ├── index.html
│   │   ├── manifest.webmanifest
│   │   ├── styles.css
│   │   └── sw.js
│   ├── README.md
│   └── server.mjs
├── scripts
│   ├── build.mjs
│   ├── capture-refero-heroes.mjs
│   └── prepare-sidecars.mjs
├── src
│   ├── App.tsx
│   ├── components
│   │   ├── chat
│   │   │   ├── AIThinkingBlock.tsx
│   │   │   ├── ChatPane.tsx
│   │   │   ├── dotmatrix-core.tsx
│   │   │   ├── dotmatrix-hooks.ts
│   │   │   ├── DotmSquare2.tsx
│   │   │   ├── DotmSquare5.tsx
│   │   │   ├── FileChangeBlock.tsx
│   │   │   ├── Markdown.tsx
│   │   │   ├── MermaidDiagram.tsx
│   │   │   ├── PlanningNextMoveBlock.tsx
│   │   │   ├── Questionnaire.tsx
│   │   │   ├── stream.ts
│   │   │   ├── TodoStrip.tsx
│   │   │   └── ToolCard.tsx
│   │   ├── AgenticPanel.tsx
│   │   ├── ConversationList.tsx
│   │   ├── DaedalusMark.tsx
│   │   ├── EditorPane.tsx
│   │   ├── FileTree.tsx
│   │   ├── GitPanel.tsx
│   │   ├── ImageContextMenu.tsx
│   │   ├── RemotePanel.tsx
│   │   ├── RyvePrediction.tsx
│   │   ├── SearchPane.tsx
│   │   ├── SettingsPane.tsx
│   │   ├── Splitter.tsx
│   │   ├── TerminalPanel.tsx
│   │   ├── UpdateBadge.tsx
│   │   ├── UpdaterLockScreen.tsx
│   │   ├── Welcome.tsx
│   │   ├── WindowControls.tsx
│   │   └── Workspace.tsx
│   ├── lib
│   │   ├── customIcons.ts
│   │   ├── fileIcon.ts
│   │   ├── ipc.ts
│   │   ├── language.ts
│   │   ├── models.ts
│   │   ├── recents.ts
│   │   └── tools.ts
│   ├── main.tsx
│   ├── styles.css
│   ├── types.ts
│   └── vite-env.d.ts
├── src-tauri
│   ├── binaries
│   │   └── .gitkeep
│   ├── build.rs
│   ├── capabilities
│   │   └── default.json
│   ├── Cargo.toml
│   ├── gen
│   │   └── schemas
│   │       ├── acl-manifests.json
│   │       ├── capabilities.json
│   │       ├── desktop-schema.json
│   │       └── macOS-schema.json
│   ├── icons
│   │   ├── 128x128.png
│   │   ├── 128x128@2x.png
│   │   ├── 32x32.png
│   │   ├── 64x64.png
│   │   ├── android
│   │   │   ├── mipmap-anydpi-v26
│   │   │   │   └── ic_launcher.xml
│   │   │   ├── mipmap-hdpi
│   │   │   │   ├── ic_launcher.png
│   │   │   │   ├── ic_launcher_foreground.png
│   │   │   │   └── ic_launcher_round.png
│   │   │   ├── mipmap-mdpi
│   │   │   │   ├── ic_launcher.png
│   │   │   │   ├── ic_launcher_foreground.png
│   │   │   │   └── ic_launcher_round.png
│   │   │   ├── mipmap-xhdpi
│   │   │   │   ├── ic_launcher.png
│   │   │   │   ├── ic_launcher_foreground.png
│   │   │   │   └── ic_launcher_round.png
│   │   │   ├── mipmap-xxhdpi
│   │   │   │   ├── ic_launcher.png
│   │   │   │   ├── ic_launcher_foreground.png
│   │   │   │   └── ic_launcher_round.png
│   │   │   ├── mipmap-xxxhdpi
│   │   │   │   ├── ic_launcher.png
│   │   │   │   ├── ic_launcher_foreground.png
│   │   │   │   └── ic_launcher_round.png
│   │   │   └── values
│   │   │       └── ic_launcher_background.xml
│   │   ├── icon.icns
│   │   ├── icon.ico
│   │   ├── icon.png
│   │   ├── ios
│   │   │   ├── AppIcon-20x20@1x.png
│   │   │   ├── AppIcon-20x20@2x-1.png
│   │   │   ├── AppIcon-20x20@2x.png
│   │   │   ├── AppIcon-20x20@3x.png
│   │   │   ├── AppIcon-29x29@1x.png
│   │   │   ├── AppIcon-29x29@2x-1.png
│   │   │   ├── AppIcon-29x29@2x.png
│   │   │   ├── AppIcon-29x29@3x.png
│   │   │   ├── AppIcon-40x40@1x.png
│   │   │   ├── AppIcon-40x40@2x-1.png
│   │   │   ├── AppIcon-40x40@2x.png
│   │   │   ├── AppIcon-40x40@3x.png
│   │   │   ├── AppIcon-512@2x.png
│   │   │   ├── AppIcon-60x60@2x.png
│   │   │   ├── AppIcon-60x60@3x.png
│   │   │   ├── AppIcon-76x76@1x.png
│   │   │   ├── AppIcon-76x76@2x.png
│   │   │   └── AppIcon-83.5x83.5@2x.png
│   │   ├── nsis-sidebar.bmp
│   │   ├── source.svg
│   │   ├── Square107x107Logo.png
│   │   ├── Square142x142Logo.png
│   │   ├── Square150x150Logo.png
│   │   ├── Square284x284Logo.png
│   │   ├── Square30x30Logo.png
│   │   ├── Square310x310Logo.png
│   │   ├── Square44x44Logo.png
│   │   ├── Square71x71Logo.png
│   │   ├── Square89x89Logo.png
│   │   └── StoreLogo.png
│   ├── src
│   │   ├── api.rs
│   │   ├── context.rs
│   │   ├── conversations.rs
│   │   ├── git.rs
│   │   ├── github.rs
│   │   ├── lib.rs
│   │   ├── main.rs
│   │   ├── memory.rs
│   │   ├── models.rs
│   │   ├── platform.rs
│   │   ├── playbooks.rs
│   │   ├── providers.rs
│   │   ├── remote.rs
│   │   ├── runs.rs
│   │   ├── state.rs
│   │   ├── swarm.rs
│   │   ├── terminal.rs
│   │   ├── tests.rs
│   │   ├── triggers.rs
│   │   ├── turns.rs
│   │   ├── updater.rs
│   │   ├── workflow.rs
│   │   └── workspace.rs
│   ├── tauri.conf.json
│   ├── tauri.linux.conf.json
│   ├── tauri.macos.conf.json
│   ├── tauri.sidecars.conf.json
│   └── tauri.windows.conf.json
├── tsconfig.json
├── tsconfig.node.json
├── untitled.txt
└── vite.config.ts
