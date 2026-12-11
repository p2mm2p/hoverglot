use core::prelude;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let stdin = tokio::io::stdin();
    let mut reader = tokio::io::BufReader::new(stdin);
    let mut lines = reader.lines();

    while let Some(line) = lines.next_line().await? {
        println!("got: {line}");
        std::fs::write("/home/p2mm2p/Programming/hoverglot/lsp_result.json", &line)?;

        let mut child = tokio::process::Command::new("rust-analyzer")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::inherit())
            .spawn()?;

        let mut child_stdin = child.stdin.take().unwrap();
        let child_stdout = child.stdout.take().unwrap();

        child_stdin.write_all(line.as_bytes()).await?;
        child_stdin.flush().await?;

        let child_reader = tokio::io::BufReader::new(child_stdout);
        let mut child_lines = child_reader.lines();
        while let Some(line) = child_lines.next_line().await? {
            println!("got child: {line}")
        }
    }
    eprintln!("EOF reached");
    Ok(())
}
