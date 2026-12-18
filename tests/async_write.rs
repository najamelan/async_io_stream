// Test:
//
// ✔ should not call start_send if poll_ready returns pending.
// ✔ return the correct amount of bytes written
// ✔ flush the sink
// ✔ all data should be present.
// ✔ return errors from poll_ready and start_send
// ✔ return error from poll_flush on next call
// ✔ return error from poll_flush on next call to poll_write_vectored
// ✔ when the flush after a write returns pending, the next write finishes it before taking new data, and returns
//   pending without taking anything while the sink can't flush (also for vectored writes and tokio).
// ✔ an error from finishing that flush is returned without taking new data.
// ✔ poll_flush finishes it, so the next write doesn't flush first.
// - don't wake up waker from sink
//
mod common;

use {
	common::         { *                   } ,
	async_io_stream::{ *                   } ,
	futures::        { *, task::noop_waker } ,
	std::{
		task::{ Poll, Context },
		pin::Pin,
		io::IoSlice,
	},
	pretty_assertions::{ assert_eq      } ,
	assert_matches::   { assert_matches } ,
	// log               :: { *                                              } ,
};


fn tester( ra: Vec<ReadyAction>, sa: Vec<SendAction>, fa: Vec<FlushAction>, data: Vec<u8> )

	-> (IoStream< TestSink, Vec<u8> >, Poll< io::Result<usize> >)
{
	let     sink  = TestSink::new( ra, sa, fa );
	let mut wrap  = IoStream::new( sink );
	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let     out   = Pin::new( &mut wrap ).poll_write( &mut cx, &data );

	(wrap, out)
}


#[ cfg( feature = "tokio_io" ) ]
//
fn tester_tokio( ra: Vec<ReadyAction>, sa: Vec<SendAction>, fa: Vec<FlushAction>, data: Vec<u8> )

	-> (IoStream< TestSink, Vec<u8> >, Poll< io::Result<usize> >)
{
	let     sink  = TestSink::new( ra, sa, fa );
	let mut wrap  = IoStream::new( sink );
	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let     out   = tokio::io::AsyncWrite::poll_write( Pin::new(&mut wrap), &mut cx, &data );

	(wrap, out)
}



// Return pending from poll_ready.
//
#[ test ]
//
fn poll_ready_pending()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Pending    ] ;
	let sa          = vec![ SendAction::Ok          ] ;
	let fa          = vec![ FlushAction::Ok         ] ;
	let data        = vec![ 1                   , 1 ] ;
	let (wrap, out) = tester( ra, sa, fa, data )      ;

	assert_matches!( out, Poll::Pending );

	assert_eq!( wrap.inner().poll_ready , 1 );
	assert_eq!( wrap.inner().start_send , 0 );
	assert_eq!( wrap.inner().poll_flush , 0 );
	assert_eq!( wrap.inner().items.len(), 0 );
}



// Return pending from poll_ready.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn poll_ready_pending_tokio()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Pending    ]  ;
	let sa          = vec![ SendAction::Ok          ]  ;
	let fa          = vec![ FlushAction::Ok         ]  ;
	let data        = vec![ 1                   , 1 ]  ;
	let (wrap, out) = tester_tokio( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Pending );

	assert_eq!( wrap.inner().poll_ready , 1 );
	assert_eq!( wrap.inner().start_send , 0 );
	assert_eq!( wrap.inner().poll_flush , 0 );
	assert_eq!( wrap.inner().items.len(), 0 );
}



// Return errors from poll_ready.
//
#[ test ]
//
fn poll_ready_error()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Error( io::ErrorKind::NotConnected ) ];
	let sa          = vec![ SendAction::Ok                                    ];
	let fa          = vec![ FlushAction::Ok                                   ];
	let data        = vec![1, 1]                 ;
	let (wrap, out) = tester( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );

	assert_eq!( wrap.inner().poll_ready , 1 );
	assert_eq!( wrap.inner().start_send , 0 );
	assert_eq!( wrap.inner().poll_flush , 0 );
	assert_eq!( wrap.inner().items.len(), 0 );
}



// Return errors from poll_ready.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn poll_ready_error_tokio()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Error( io::ErrorKind::NotConnected ) ];
	let sa          = vec![ SendAction::Ok                                    ];
	let fa          = vec![ FlushAction::Ok                                   ];
	let data        = vec![1, 1]                       ;
	let (wrap, out) = tester_tokio( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );

	assert_eq!( wrap.inner().poll_ready , 1 );
	assert_eq!( wrap.inner().start_send , 0 );
	assert_eq!( wrap.inner().poll_flush , 0 );
	assert_eq!( wrap.inner().items.len(), 0 );
}



// Normal use case, 2 buffers to one write.
//
#[ test ]
//
fn normal_use()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Ok    ];
	let sa          = vec![ SendAction::Ok     ];
	let fa          = vec![ FlushAction::Ok    ];
	let data        = vec![ 1              , 1 ];
	let (wrap, out) = tester( ra, sa, fa, data );

	assert_matches!( out, Poll::Ready( Ok(n) ) => assert_eq!( n, 2 ) );

	assert_eq!( wrap.inner().poll_ready , 1          );
	assert_eq!( wrap.inner().start_send , 1          );
	assert_eq!( wrap.inner().poll_flush , 1          );
	assert_eq!( wrap.inner().items.len(), 1          );
	assert_eq!( wrap.inner().items[0]   , vec![1, 1] );
}



// Normal use case, 2 buffers to one write.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn normal_use_tokio()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Ok    ]       ;
	let sa          = vec![ SendAction::Ok     ]       ;
	let fa          = vec![ FlushAction::Ok    ]       ;
	let data        = vec![ 1              , 1 ]       ;
	let (wrap, out) = tester_tokio( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Ok(n) ) => assert_eq!( n, 2 ) );

	assert_eq!( wrap.inner().poll_ready , 1          );
	assert_eq!( wrap.inner().start_send , 1          );
	assert_eq!( wrap.inner().poll_flush , 1          );
	assert_eq!( wrap.inner().items.len(), 1          );
	assert_eq!( wrap.inner().items[0]   , vec![1, 1] );
}



// Return errors from start_send.
//
#[ test ]
//
fn send_error()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Ok                                  ];
	let sa          = vec![ SendAction::Error( io::ErrorKind::NotConnected ) ];
	let fa          = vec![ FlushAction::Ok                                  ];
	let data        = vec![1, 1]                 ;
	let (wrap, out) = tester( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );

	assert_eq!( wrap.inner().poll_ready , 1 );
	assert_eq!( wrap.inner().start_send , 1 );
	assert_eq!( wrap.inner().poll_flush , 0 );
	assert_eq!( wrap.inner().items.len(), 0 );
}



// Return errors from start_send.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn send_error_tokio()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra          = vec![ ReadyAction::Ok                                  ];
	let sa          = vec![ SendAction::Error( io::ErrorKind::NotConnected ) ];
	let fa          = vec![ FlushAction::Ok                                  ];
	let data        = vec![1, 1]                       ;
	let (wrap, out) = tester_tokio( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );

	assert_eq!( wrap.inner().poll_ready , 1 );
	assert_eq!( wrap.inner().start_send , 1 );
	assert_eq!( wrap.inner().poll_flush , 0 );
	assert_eq!( wrap.inner().items.len(), 0 );
}



// Return errors from flush on next poll_write.
//
#[ test ]
//
fn flush_error_return_from_poll_write()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra              = vec![ ReadyAction::Ok                                   ];
	let sa              = vec![ SendAction::Ok                                    ];
	let fa              = vec![ FlushAction::Error( io::ErrorKind::NotConnected ) ];
	let data            = vec![1, 1]                 ;
	let (mut wrap, out) = tester( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Ok(n) ) => assert_eq!( n, 2 ) );

	assert_eq!( wrap.inner().poll_ready , 1          );
	assert_eq!( wrap.inner().start_send , 1          );
	assert_eq!( wrap.inner().poll_flush , 1          );
	assert_eq!( wrap.inner().items.len(), 1          );
	assert_eq!( wrap.inner().items[0]   , vec![1, 1] );

	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let     out   = Pin::new( &mut wrap ).poll_write( &mut cx, &[1] );

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );
}



// Return errors from flush on next poll_write.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn flush_error_return_from_poll_write_tokio()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra              = vec![ ReadyAction::Ok                                   ];
	let sa              = vec![ SendAction::Ok                                    ];
	let fa              = vec![ FlushAction::Error( io::ErrorKind::NotConnected ) ];
	let data            = vec![1, 1]                       ;
	let (mut wrap, out) = tester_tokio( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Ok(n) ) => assert_eq!( n, 2 ) );

	assert_eq!( wrap.inner().poll_ready , 1          );
	assert_eq!( wrap.inner().start_send , 1          );
	assert_eq!( wrap.inner().poll_flush , 1          );
	assert_eq!( wrap.inner().items.len(), 1          );
	assert_eq!( wrap.inner().items[0]   , vec![1, 1] );

	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let     out   = Pin::new( &mut wrap ).poll_write( &mut cx, &[1] );

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );
}



// Return errors from flush on next poll_write_vectored.
//
#[ test ]
//
fn flush_error_return_from_poll_write_vectored()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra              = vec![ ReadyAction::Ok                                   ];
	let sa              = vec![ SendAction::Ok                                    ];
	let fa              = vec![ FlushAction::Error( io::ErrorKind::NotConnected ) ];
	let data            = vec![1, 1]                 ;
	let (mut wrap, out) = tester( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Ok(n) ) => assert_eq!( n, 2 ) );

	assert_eq!( wrap.inner().poll_ready , 1          );
	assert_eq!( wrap.inner().start_send , 1          );
	assert_eq!( wrap.inner().poll_flush , 1          );
	assert_eq!( wrap.inner().items.len(), 1          );
	assert_eq!( wrap.inner().items[0]   , vec![1, 1] );

	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let     out   = Pin::new( &mut wrap ).poll_write_vectored( &mut cx, &[IoSlice::new( &[] )] );

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );
}



// Return errors from flush on next poll_write_vectored.
//
#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn flush_error_return_from_poll_write_vectored_tokio()
{
	// flexi_logger::Logger::with_str( "trace" ).start().expect( "flexi_logger");
	let ra              = vec![ ReadyAction::Ok                                   ];
	let sa              = vec![ SendAction::Ok                                    ];
	let fa              = vec![ FlushAction::Error( io::ErrorKind::NotConnected ) ];
	let data            = vec![1, 1]                       ;
	let (mut wrap, out) = tester_tokio( ra, sa, fa, data ) ;

	assert_matches!( out, Poll::Ready( Ok(n) ) => assert_eq!( n, 2 ) );

	assert_eq!( wrap.inner().poll_ready , 1          );
	assert_eq!( wrap.inner().start_send , 1          );
	assert_eq!( wrap.inner().poll_flush , 1          );
	assert_eq!( wrap.inner().items.len(), 1          );
	assert_eq!( wrap.inner().items[0]   , vec![1, 1] );

	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let     out   = Pin::new( &mut wrap ).poll_write_vectored( &mut cx, &[IoSlice::new( &[] )] );

	assert_matches!( out, Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected ) );
}



fn write( wrap: &mut IoStream< TestSink, Vec<u8> >, data: &[u8] ) -> Poll< io::Result<usize> >
{
	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );

	Pin::new( wrap ).poll_write( &mut cx, data )
}



// The flush after the first write returns pending, eg. because the TCP send buffer is full. The next write
// mustn't take new data before that flush is done.
//
#[ test ]
//
fn pending_flush_finished_before_next_write()
{
	let ra = vec![ ReadyAction::Ok, ReadyAction::Ok ];
	let sa = vec![ SendAction::Ok , SendAction::Ok  ];
	let fa = vec!
	[
		FlushAction::Pending,
		FlushAction::Pending,
		FlushAction::Ok,
		FlushAction::Ok,
	];
	let mut wrap = IoStream::new( TestSink::new(ra, sa, fa) );

	// The data is taken, even though the flush is pending.
	//
	assert_matches!( write(&mut wrap, &[1, 1]), Poll::Ready(Ok(2)) );

	assert_eq!( wrap.inner().poll_flush, 1 );

	// The flush is still pending: take nothing.
	//
	assert_matches!( write(&mut wrap, &[2]), Poll::Pending );

	assert_eq!( wrap.inner().poll_flush, 2 );
	assert_eq!( wrap.inner().poll_ready, 1 );
	assert_eq!( wrap.inner().start_send, 1 );

	// The flush finishes, then the new data is taken and flushed.
	//
	assert_matches!( write(&mut wrap, &[2]), Poll::Ready(Ok(1)) );

	assert_eq!( wrap.inner().poll_flush, 4                         );
	assert_eq!( wrap.inner().poll_ready, 2                         );
	assert_eq!( wrap.inner().items     , vec![vec![1, 1], vec![2]] );
}



#[ cfg( feature = "tokio_io" ) ]
#[ test ]
//
fn pending_flush_finished_before_next_write_tokio()
{
	let ra = vec![ ReadyAction::Ok, ReadyAction::Ok ];
	let sa = vec![ SendAction::Ok , SendAction::Ok  ];
	let fa = vec!
	[
		FlushAction::Pending,
		FlushAction::Pending,
		FlushAction::Ok,
		FlushAction::Ok,
	];
	let mut wrap  = IoStream::new( TestSink::new(ra, sa, fa) );
	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let mut write = |data: &[u8]| tokio::io::AsyncWrite::poll_write( Pin::new(&mut wrap), &mut cx, data );

	assert_matches!( write(&[ 1, 1 ]), Poll::Ready(Ok(2)) );
	assert_matches!( write(&[ 2    ]), Poll::Pending      );
	assert_matches!( write(&[ 2    ]), Poll::Ready(Ok(1)) );

	assert_eq!( wrap.inner().poll_flush, 4                         );
	assert_eq!( wrap.inner().start_send, 2                         );
	assert_eq!( wrap.inner().items     , vec![vec![1, 1], vec![2]] );
}



#[ test ]
//
fn pending_flush_finished_before_next_write_vectored()
{
	let ra = vec![ ReadyAction::Ok, ReadyAction::Ok ];
	let sa = vec![ SendAction::Ok , SendAction::Ok  ];
	let fa = vec!
	[
		FlushAction::Pending,
		FlushAction::Pending,
		FlushAction::Ok,
		FlushAction::Ok,
	];
	let mut wrap  = IoStream::new( TestSink::new(ra, sa, fa) );
	let     waker = noop_waker();
	let mut cx    = Context::from_waker( &waker );
	let mut write = |data: &[u8]| Pin::new( &mut wrap ).poll_write_vectored( &mut cx, &[IoSlice::new( data )] );

	assert_matches!( write(&[ 1, 1 ]), Poll::Ready(Ok(2)) );
	assert_matches!( write(&[ 2    ]), Poll::Pending      );
	assert_matches!( write(&[ 2    ]), Poll::Ready(Ok(1)) );

	assert_eq!( wrap.inner().poll_flush, 4                         );
	assert_eq!( wrap.inner().start_send, 2                         );
	assert_eq!( wrap.inner().items     , vec![vec![1, 1], vec![2]] );
}



// If finishing the flush fails, return the error and don't take the data.
//
#[ test ]
//
fn pending_flush_error()
{
	let     ra   = vec![ ReadyAction::Ok     , ReadyAction::Ok                                   ];
	let     sa   = vec![ SendAction::Ok      , SendAction::Ok                                    ];
	let     fa   = vec![ FlushAction::Pending, FlushAction::Error( io::ErrorKind::NotConnected ) ];
	let mut wrap = IoStream::new( TestSink::new(ra, sa, fa) );

	assert_matches!( write(&mut wrap, &[1, 1]), Poll::Ready(Ok(2)) );

	assert_matches!
	(
		write( &mut wrap, &[2] ),
		Poll::Ready( Err(e) ) => assert_eq!( e.kind(), io::ErrorKind::NotConnected )
	);

	assert_eq!( wrap.inner().poll_ready, 1 );
	assert_eq!( wrap.inner().start_send, 1 );
}



// After a successful poll_flush, there's nothing left to finish before the next write.
//
#[ test ]
//
fn poll_flush_finishes_pending_flush()
{
	let     ra    = vec![ ReadyAction::Ok     , ReadyAction::Ok                  ] ;
	let     sa    = vec![ SendAction::Ok      , SendAction::Ok                   ] ;
	let     fa    = vec![ FlushAction::Pending, FlushAction::Ok, FlushAction::Ok ] ;
	let mut wrap  = IoStream::new( TestSink::new(ra, sa, fa) )                     ;
	let     waker = noop_waker()                  ;
	let mut cx    = Context::from_waker( &waker ) ;

	assert_matches!( write(&mut wrap, &[1, 1])              , Poll::Ready(Ok(2 )) );
	assert_matches!( Pin::new(&mut wrap).poll_flush(&mut cx), Poll::Ready(Ok(())) );

	// Only the flush after the write.
	//
	assert_matches!( write(&mut wrap, &[2]), Poll::Ready(Ok(1)) );

	assert_eq!( wrap.inner().poll_flush, 3 );
}
