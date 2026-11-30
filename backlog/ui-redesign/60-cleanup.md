---
status: done
---
# Cleanup

Remove the `examples/` folder (inspiration images, `mockup.html` and the mockup PNGs): the redesign is in the app, so nothing needs it anymore. Check that nothing in the repo still refers to `examples/` (`git grep examples/`), except this backlog.

## Result

`examples/` removed: `example1.png`, `example2.jpeg`, `mockup.html`, `render.sh` and the three `mockup-*.png`. `git grep examples` outside `backlog/` finds nothing.

## Review

| Reported | Fixed |
|---|---|
| Backlog files still name `examples/` paths | No: historical plan text, excluded by the phase |
