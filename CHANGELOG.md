# async_io_stream - CHANGELOG


## [Unreleased]

[Unreleased]: https://github.com/najamelan/async_io_stream/compare/0.4.1...dev


## [0.4.1] - 2026-12-18

[0.4.1]: https://github.com/najamelan/async_io_stream/compare/0.4.0...0.4.1

### Fixed

  - When the flush after a write returned `Pending` (eg. the TCP send buffer was full), `IoStream` ignored it and
    kept taking new data, so the sink's buffer could grow without limit, and the data could stay there. Now the next
    write finishes that flush first, and returns `Pending` without taking new data until the sink has flushed.
  - Docs: the code said that flushing after each write makes `IoStream` safe to use with `futures::io::copy_buf`,
    which only flushes at the end. That's not true when that flush returns `Pending`: the README now explains when
    callers have to flush, and why tokio's copy works where `futures::io::copy_buf` can deadlock.


## [0.4.0] - 2026-12-17

[0.4.0]: https://github.com/najamelan/async_io_stream/compare/0.3.3...0.4.0

### Updated

  - **BREAKING CHANGE**: pharos 0.6. `Observable::observe` is no longer async in pharos 0.6, and
    `ObservableLocal` is removed, so `IoStream` with the `map_pharos` feature now only implements
    `Observable`, forwarding to the inner stream. It only requires the inner stream to implement
    `Observable`, the extra bounds were only needed for the future. See the
    [pharos changelog](https://github.com/najamelan/pharos/blob/master/CHANGELOG.md) for why `observe`
    is sync now.
  - Rust edition 2024. This requires Rust 1.85.

### Fixed

  - `AsyncBufRead::poll_fill_buf` panicked with `unreachable!()` when the stream yielded an empty
    chunk (eg. an empty websocket message). Empty chunks are now skipped, like `poll_read` does.
  - README: outdated links, the stream items need `AsRef<[u8]>`, typos.


## [0.3.3] - 2021-11-01

[0.3.3]: https://github.com/najamelan/async_io_stream/compare/0.3.2...0.3.3

### Fixed

  - update deps and migrate to edition 2021.


## [0.3.2] - 2021-06-10

[0.3.2]: https://github.com/najamelan/async_io_stream/compare/0.3.1...0.3.2

### Fixed

  - remove `external_doc` feature which makes rustdoc 1.54 choke.


## [0.3.1] - 2021-02-18

[0.3.1]: https://github.com/najamelan/async_io_stream/compare/0.3.0...0.3.1

### Fixed

  - Map `pharos::ObservableLocal` for `!Send` streams.


## [0.3.0] - 2021-02-17

[0.3.0]: https://github.com/najamelan/async_io_stream/compare/0.2.0...0.3.0

### Fixed
  - update pharos to 0.5


## [0.2.0] - 2020-12-29

[0.2.0]: https://github.com/najamelan/async_io_stream/compare/0.2.0-beta.1...0.2.0

### Added
  - tokio version 1 support.


## [0.2.0-beta.1] - 2020-10-29

[0.2.0-beta.1]: https://github.com/najamelan/async_io_stream/compare/0.1.0...0.2.0-beta.1

### Added
  - tokio 0.3 support, will be out of beta when tokio 1.0 lands.


## 0.1.0 - 2020-03-17

	- initial release




