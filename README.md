# async_io_stream

[![standard-readme compliant](https://img.shields.io/badge/readme%20style-standard-brightgreen.svg?style=flat-square)](https://github.com/RichardLitt/standard-readme)
[![Build Status](https://github.com/najamelan/async_io_stream/workflows/ci/badge.svg?branch=master)](https://github.com/najamelan/async_io_stream/actions)
[![Docs](https://docs.rs/async_io_stream/badge.svg)](https://docs.rs/async_io_stream)
[![crates.io](https://img.shields.io/crates/v/async_io_stream.svg)](https://crates.io/crates/async_io_stream)


> IntoAsyncRead on steroids

Provides a similar functionality as [`futures-util::IntoAsyncRead`](https://docs.rs/futures/latest/futures/stream/trait.TryStreamExt.html#method.into_async_read). This crate handles both AsyncRead and AsyncWrite for an underlying type
that implements `Stream` and `Sink`. The stream needs to be a `TryStream` over `I: AsRef<[u8]>` and `std::io::Error`. The `Sink`
must be over `I: From< Vec<u8> >` with the same error.

The main other difference is that we will always try to use the complete buffer(s) provided by clients. That is for `poll_read`,
if more items are available on the `Stream`, we try to fill the entire buffer by using several messages. Implementations are
provided for vectored io in order to use all buffers maximally, compared to the default implementation which would only take
into account the first buffer.

For the `Sink` all data passed in is made into one item of the `Sink`.

[`AsyncBufRead`](https://docs.rs/futures/latest/futures/io/trait.AsyncBufRead.html) is also implemented, which can be used to
avoid a copy of the data when reading.

Care is taken when polling the underlying `Stream` several times, to send a dummy waker so the underlying `Stream` doesn't try to wake up the task when we didn't return `Poll::Pending`. This is, if we already have data to return, we can't return `Poll::Pending`. If the underlying `Stream` returns an error, we will buffer it for the next poll.


## Table of Contents

- [Install](#install)
   - [Upgrade](#upgrade)
   - [Dependencies](#dependencies)
   - [Security](#security)
- [Usage](#usage)
   - [Basic Example](#basic-example)
   - [Flushing](#flushing)
   - [API](#api)
- [Contributing](#contributing)
   - [Code of Conduct](#code-of-conduct)
- [License](#license)


## Install
With [cargo add](https://github.com/killercup/cargo-edit):
`cargo add async_io_stream`

With [cargo yaml](https://gitlab.com/storedbox/cargo-yaml):
```yaml
dependencies:

   async_io_stream: ^0.4
```

With Cargo.toml
```toml
[dependencies]

    async_io_stream = "0.4"
```

### Upgrade

Please check out the [changelog](https://github.com/najamelan/async_io_stream/blob/master/CHANGELOG.md) when upgrading.


### Dependencies

This crate has few dependencies. Cargo will automatically handle its dependencies for you.

Optionally with the `map_pharos` feature, the `Observable` trait is re-implemented and forwarded to the inner type.
This allows out of band error handling, as `AsyncRead`/`AsyncWrite` can only return `std::io::Error` and codecs will usually
stop processing the transport as soon as any error is returned. This allows notifying clients of non-fatal errors or events.

When the `tokio_io` feature is enabled, implementation for the traits `AsyncRead`/`AsyncWrite` from tokio are provided.


### Security

This crate uses `#![ forbid(unsafe_code) ]`. There is no maximum size protection for the buffers. The crate has not been
fuzz tested as we never interpret any of the data that passes through.


## Usage

### Basic example

```rust
use
{
   async_io_stream :: { IoStream              } ,
   futures::io     :: { AsyncWrite, AsyncRead } ,
   futures         :: { Stream, Sink          } ,
   std             :: { io                    } ,
};

fn usage( transport: impl Stream< Item=Result<Vec<u8>, io::Error> > + Sink< Vec<u8>, Error=io::Error > + Unpin )

   -> impl AsyncRead + AsyncWrite + Unpin
{
	IoStream::new( transport )
}

```

### Flushing

The `Sink` underneath can buffer. Eg. tungstenite keeps websocket frames in a buffer until it's flushed. `IoStream`
does two things so that data doesn't stay there:

- After each write it tries to flush right away, because many callers only flush at the very end.
- That flush can return `Pending`, eg. when the TCP send buffer is full. The data was already given to the sink, so
  `poll_write` still reports it as written: returning `Pending` would mean nothing was taken, and the caller would send
  it again. Instead, the next write finishes that flush first, and returns `Pending` without taking new data until the
  sink has flushed. That's how a `TcpStream` behaves when the kernel buffer is full.

This makes it unlikely, but can't guarantee it for the last write: if its flush finds the send buffer full, and the
caller doesn't write again or call `poll_flush`, that data stays in the sink's buffer. As with any `AsyncWrite` that
buffers, like `BufWriter`, **the caller has to flush**, eg. with `AsyncWriteExt::flush` when it waits for an answer.

Be careful with copying. `futures::io::copy_buf` (and `copy`) only flush when the reader reaches the end. If the
other side waits for the data before it sends more or closes, eg. an echo that copies from the read half to the write
half of the same connection, it deadlocks: the peer waits for the end of the echo, while `copy_buf` waits for the
peer. Whether it happens depends on whether the last flush finds the send buffer full, so it hangs only sometimes.
tokio's copy doesn't have this problem: it flushes whenever the reader has nothing ready. `tokio::io::copy` does
since tokio 1.10, `tokio::io::copy_buf` since tokio 1.54. With the `tokio_io` feature `IoStream` implements tokio's
`AsyncRead` and `AsyncWrite`, so they can be used. Otherwise, write a loop that reads, writes and flushes each chunk.


## API

API documentation can be found on [docs.rs](https://docs.rs/async_io_stream).


## Contributing

Please check out the [contribution guidelines](https://github.com/najamelan/async_io_stream/blob/master/CONTRIBUTING.md).


### Code of conduct

Any of the behaviors described in [point 4 "Unacceptable Behavior" of the Citizens Code of Conduct](https://github.com/stumpsyn/policies/blob/master/citizen_code_of_conduct.md#4-unacceptable-behavior) are not welcome here and might get you banned. If anyone including maintainers and moderators of the project fail to respect these/your limits, you are entitled to call them out.

## License

[Unlicence](https://unlicense.org/)

