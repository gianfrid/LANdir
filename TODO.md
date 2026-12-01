# TODO

- **qr-scale-1** — The host view's QR code is a fixed 220 logical px
  (`app/lib/src/views/host_view.dart`), so it stays small on a
  maximized desktop window. Scale it with the running pane's size:
  floor 220 (phone behavior unchanged), cap so the QR never crowds out
  URL and controls; widget tests per window size (phone floor, expanded
  desktop, cap).

Each unit gets its own `docs/plans/<date>-<slug>.md` before
implementation (todo-plan-workflow); the entry is removed in the commit
that completes it.
