# Pull Request

## Summary

<!-- What does this PR change and why? -->

## Linked issue

Closes #

## Type of change

- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Test coverage
- [ ] Refactor / chore
- [ ] CI / build

## Checklist

- [ ] `make test` passes.
- [ ] `make lint` (clippy, `-D warnings`) passes.
- [ ] `make fmt-check` passes.
- [ ] Every state change emits an event.
- [ ] `require_auth()` on privileged / user-specific calls.
- [ ] No `unwrap()` / `panic!` in contract logic; arithmetic is checked.
- [ ] Storage TTLs extended where storage is written.
- [ ] Tests cover happy path, auth failures, boundaries and error variants.
- [ ] Docs / rustdoc updated for interface changes.
- [ ] Linked an issue with `Closes #N`.

## Screenshots / logs

<!-- Optional: paste tx hashes, `make test` output or screenshots. -->
