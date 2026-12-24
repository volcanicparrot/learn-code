//! Demo binary: `Runtime::block_on` (5.9) without a server socket.

fn main() {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        println!("join: {:?}", async_web::join_pair().await);
        println!("select: {}", async_web::select_first().await);
        println!("spawn_double(21): {}", async_web::spawn_double(21).await);
        println!(
            "channel_sum: {}",
            async_web::channel_sum(vec![1, 2, 3, 4]).await
        );
        println!("stream_sum: {}", async_web::stream_sum(&[5, 6, 7]).await);
    });
}
