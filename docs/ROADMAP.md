# Roadmap

The first public release (0.1.0) is a stable native chess analysis application.

1. Bootstrap: native window, development environment, CI and reproducible locks.
2. Application shell: layout, themes, tabs and panels.
3. Chess board and rules: Shakmaty, legal moves, navigation and position editing.
4. Game editor: FEN, PGN, variations and annotations.
5. Engine management: asynchronous UCI communication, settings, cancellation and failures.
6. Analysis: MultiPV, evaluations, statistics and responsive UI.
7. Persistence, profiling, platform testing and release packaging.

Future work: large databases, professional analysis, local engine tournaments,
online bot competitions, remote engines, training and extensions. Database and
tournament implementations are not final until evaluated.

Plyra Mesh (distributed engine search) and team cluster competitions are research
goals, not first-release requirements. Keep engine integration independent of
UI and avoid premature distributed infrastructure.

Linux and Windows are initial verification targets; macOS support is a goal.
