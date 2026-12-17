#![ cfg( feature = "map_pharos" ) ]

// Tested:
//
// ✔ IoStream forwards observe to the inner stream.
//
use
{
	async_io_stream :: { IoStream                                           } ,
	futures         :: { executor::block_on, SinkExt, StreamExt             } ,
	pharos          :: { Events, Observable, ObserveConfig, PharErr, Pharos } ,
};


// The inner type only needs to be Observable for this test.
//
struct Inner
{
	pharos: Pharos<u8>,
}


impl Observable<u8> for Inner
{
	type Error = PharErr;


	fn observe( &mut self, options: ObserveConfig<u8> ) -> Result< Events<u8>, Self::Error >
	{
		self.pharos.observe( options )
	}
}



#[ test ]
//
fn forward_observe()
{
	let mut io: IoStream< Inner, Vec<u8> > = IoStream::new( Inner { pharos: Pharos::default() } );
	let mut events = io.observe( ObserveConfig::default() ).expect( "observe" );

	block_on( async
	{
		io.inner_mut().pharos.send(5).await.expect( "send" );

		drop(io);

		assert_eq!( events.next().await, Some(5) );
		assert_eq!( events.next().await, None    );
	});
}
