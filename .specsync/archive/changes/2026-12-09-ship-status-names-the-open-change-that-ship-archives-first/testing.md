---
change: ship-status-names-the-open-change-that-ship-archives-first
artifact: testing
---

# Testing

`ship_status_names_the_change_ship_would_archive_first` in `tests/integration/ship_status_archive_order.rs` opens two documentation changes. It checks the later one last, so that change's verification is current. Before its review, and again after the review that would otherwise make it ready to finalize, `change ship-status` must exit 1, list the sentence `change ship <later> --dry-run` prints, and point `Next:` at the earlier change. The earlier change's own ship-status must not list that sentence.

On the unfixed binary the later change's ship-status exits 0. After the review it also says ready to finalize and names `change ship <later>`.

Run `cargo test --test integration ship_status_names_the_change_ship_would_archive_first`.

Re-run on this tree after the implementing turn stopped: 1 passed, 0 failed, 829 filtered out, exit 0, 29.92s. The other 829 integration tests were not run.
