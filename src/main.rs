mod lib;
use lib::QuizVideo;
use fframes::RenderOptions;

fn main() -> std::process::ExitCode {
    let video = QuizVideo::new();
    fframes::cli::new(&video, RenderOptions::default())
        .default_output("video-quiz.mp4")
        .run()
}
