use fframes::{AudioMap, FFramesContext, Frame, Video};
use serde::Deserialize;

const INTRO_SECONDS: f32 = 7.0;
const QUESTION_SECONDS: f32 = 20.0;
const REVEAL_SECONDS: f32 = 4.0;
const OUTRO_SECONDS: f32 = 3.0;
const CYCLE_SECONDS: f32 = QUESTION_SECONDS + REVEAL_SECONDS;

#[derive(Debug, Deserialize)]
struct QuizQuestion {
    question: String,
    options: Vec<String>,
    correct: usize,
    explanation: String,
}

pub struct QuizVideo {
    questions: Vec<QuizQuestion>,
}

impl QuizVideo {
    pub fn new() -> Self {
        let questions: Vec<QuizQuestion> =
            serde_json::from_str(include_str!("../data/questions.json"))
                .expect("data/questions.json debe contener preguntas válidas");
        Self { questions }
    }
}

fn make_spiral_path() -> String {
    let mut path = String::new();
    let turns = 4.2_f32;
    let max_radius = 1180.0_f32;
    let steps = 1600;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let angle = t * turns * std::f32::consts::TAU;
        let radius = 18.0 + t * max_radius;
        let x = 960.0 + angle.cos() * radius;
        let y = 540.0 + angle.sin() * radius;
        if i == 0 { path.push_str(&format!("M {x:.1} {y:.1}")); }
        else { path.push_str(&format!(" L {x:.1} {y:.1}")); }
    }
    path
}

fn wrap_text(input: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in input.split_whitespace() {
        let candidate_len = if current.is_empty() { word.len() } else { current.len() + 1 + word.len() };
        if candidate_len > max_chars && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() { current.push(' '); }
        current.push_str(word);
        if lines.len() == max_lines { break; }
    }
    if !current.is_empty() && lines.len() < max_lines { lines.push(current); }
    lines
}

impl Video for QuizVideo {
    const FPS: usize = 30;
    const WIDTH: usize = 1920;
    const HEIGHT: usize = 1080;

    fn duration(&self) -> fframes::Duration<'_> {
        fframes::Duration::Seconds(
            (INTRO_SECONDS + self.questions.len() as f32 * CYCLE_SECONDS + OUTRO_SECONDS) as f64
        )
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame(&self, frame: Frame, ctx: &FFramesContext) -> fframes::Svgr<'_> {
        let time = frame.seconds();
        let intro = time < INTRO_SECONDS;
        let after_intro = (time - INTRO_SECONDS).max(0.0);
        let total_questions_time = self.questions.len() as f32 * CYCLE_SECONDS;
        let finished = after_intro >= total_questions_time;
        let q_index = ((after_intro / CYCLE_SECONDS).floor() as usize)
            .min(self.questions.len().saturating_sub(1));
        let local = after_intro - q_index as f32 * CYCLE_SECONDS;
        let revealing = !intro && !finished && local >= QUESTION_SECONDS;
        let remaining = if intro {
            (INTRO_SECONDS - time).ceil().max(0.0)
        } else if finished {
            0.0
        } else if revealing {
            (REVEAL_SECONDS - (local - QUESTION_SECONDS)).ceil().max(0.0)
        } else {
            (QUESTION_SECONDS - local).ceil().max(0.0)
        };
        let question = &self.questions[q_index];
        let q_lines = wrap_text(&question.question, 66, 3);
        let e_lines = wrap_text(&question.explanation, 86, 2);
        let q1 = q_lines.get(0).map(String::as_str).unwrap_or("");
        let q2 = q_lines.get(1).map(String::as_str).unwrap_or("");
        let q3 = q_lines.get(2).map(String::as_str).unwrap_or("");
        let e1 = e_lines.get(0).map(String::as_str).unwrap_or("");
        let e2 = e_lines.get(1).map(String::as_str).unwrap_or("");
        let option_a = question.options.first().map(String::as_str).unwrap_or("");
        let option_b = question.options.get(1).map(String::as_str).unwrap_or("");
        let progress = if intro { 0.0 } else if finished { 1.0 } else {
            (q_index as f32 + local / CYCLE_SECONDS) / self.questions.len() as f32
        };
        let timer_text = format!("{:02.0}", remaining);
        let question_label = format!("PREGUNTA {:02}", q_index + 1);
        let correct_a = revealing && question.correct == 0;
        let correct_b = revealing && question.correct == 1;
        let option_a_fill = if correct_a { "#18c964" } else { "#1744b7" };
        let option_b_fill = if correct_b { "#18c964" } else { "#1744b7" };
        let option_a_opacity = if revealing && !correct_a { 0.38 } else { 1.0 };
        let option_b_opacity = if revealing && !correct_b { 0.38 } else { 1.0 };
        let reveal_opacity = if revealing { 1.0 } else { 0.0 };
        let intro_opacity = if intro { 1.0 } else { 0.0 };
        let end_opacity = if finished { 1.0 } else { 0.0 };
        let timer_progress = if intro { remaining / INTRO_SECONDS } else if revealing {
            remaining / REVEAL_SECONDS
        } else { remaining / QUESTION_SECONDS };
        let pulse = 1.0 + (time * 2.1).sin() * 0.006;
        let drift = (time * 0.35).sin() * 26.0;
        let spiral_path = make_spiral_path();
        let spiral_rotation = (time * 0.35) % 360.0;

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080"
                 width={ctx.current_video_size.width} height={ctx.current_video_size.height}>
                <defs>
                    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
                        <stop offset="0%" stop-color="#2868ed"/>
                        <stop offset="52%" stop-color="#173da8"/>
                        <stop offset="100%" stop-color="#0d256e"/>
                    </linearGradient>
                    <linearGradient id="gold" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0%" stop-color="#ffe36a"/>
                        <stop offset="100%" stop-color="#ffb900"/>
                    </linearGradient>
                </defs>
                <rect width="1920" height="1080" fill="url(#bg)"/>
                <g transform={format!("rotate({spiral_rotation:.2} 960 540)")} fill="none">
                    <path d={spiral_path.clone()} stroke="#8acaff" stroke-width="34" opacity="0.055" stroke-linecap="round"/>
                    <path d={spiral_path} stroke="#b8e4ff" stroke-width="5" opacity="0.22" stroke-linecap="round"/>
                </g>
                <rect x="62" y="48" width="1796" height="984" rx="34" fill="none" stroke="#8acaff" stroke-width="4"/>
                <text x="100" y="112" fill="#ffffff" font-family="DejaVu Sans" font-size="25" font-weight="900" letter-spacing="5">VIDEO QUIZ</text>
                <text x="1820" y="112" text-anchor="end" fill="#dbeaff" font-family="DejaVu Sans" font-size="19" font-weight="800" letter-spacing="3">TRIVIA - VERDADERO / FALSO</text>
                <rect x="120" y="160" width="1680" height="96" rx="48" fill="url(#gold)" stroke="#ffffff" stroke-width="5"/>
                <text x="960" y="220" text-anchor="middle" fill="#14234f" font-family="DejaVu Sans" font-size="34" font-weight="900" letter-spacing="3">{question_label}</text>
                <circle cx="1690" cy="208" r="62" fill="#102d82" stroke="#b8e4ff" stroke-width="8"/>
                <circle cx="1690" cy="208" r="53" fill="none" stroke="#ffffff" stroke-width="7" opacity="0.24"/>
                <circle cx="1690" cy="208" r="53" fill="none" stroke="#22c55e" stroke-width="7"
                        stroke-dasharray={format!("{:.1} 333", 333.0 * timer_progress)} transform="rotate(-90 1690 208)"/>
                <text x="1690" y="221" text-anchor="middle" fill="#ffffff" font-family="DejaVu Sans" font-size="38" font-weight="900">{timer_text}</text>
                <rect x="120" y="300" width="1680" height="340" rx="30" fill="#091847" opacity="0.35"/>
                <rect x="120" y="286" width="1680" height="340" rx="30" fill="#ffffff" stroke="#ffd000" stroke-width="9"
                      transform={format!("scale({pulse:.4} 1) translate({:.2} 0)", -960.0 * (pulse - 1.0))}/>
                <g fill="#0f1d4a" text-anchor="middle" font-family="DejaVu Sans" font-weight="900">
                    <text x="960" y="390" font-size="48">{q1}</text>
                    <text x="960" y="458" font-size="48">{q2}</text>
                    <text x="960" y="526" font-size="48">{q3}</text>
                </g>
                <rect x="120" y="690" width="810" height="168" rx="26" fill={option_a_fill} stroke="#8bd0ff" stroke-width="5" opacity={option_a_opacity}/>
                <rect x="990" y="690" width="810" height="168" rx="26" fill={option_b_fill} stroke="#8bd0ff" stroke-width="5" opacity={option_b_opacity}/>
                <circle cx="205" cy="774" r="34" fill="url(#gold)"/>
                <circle cx="1075" cy="774" r="34" fill="url(#gold)"/>
                <g fill="#17234d" font-family="DejaVu Sans" font-size="35" font-weight="900" text-anchor="middle">
                    <text x="205" y="786">A</text><text x="1075" y="786">B</text>
                </g>
                <g fill="#ffffff" font-family="DejaVu Sans" font-size="54" font-weight="900">
                    <text x="270" y="793">{option_a}</text>
                    <text x="1140" y="793">{option_b}</text>
                </g>
                <rect x="120" y="908" width="1680" height="12" rx="6" fill="#ffffff" opacity="0.22"/>
                <rect x="120" y="908" width={1680.0 * progress} height="12" rx="6" fill="url(#gold)"/>
                <text x="120" y="970" fill="#dbeaff" font-family="DejaVu Sans" font-size="21" font-weight="800">EXAMEN - 20 PREGUNTAS</text>
                <text x="1800" y="970" text-anchor="end" fill="#dbeaff" font-family="DejaVu Sans" font-size="21" font-weight="800">{format!("{:02} / 20", (q_index + 1).min(20))}</text>
                <rect x="120" y="690" width="1680" height="250" rx="28" fill="#091847" opacity={reveal_opacity}/>
                <text x="960" y="765" text-anchor="middle" fill="#ffe36a" font-family="DejaVu Sans" font-size="50" font-weight="900" opacity={reveal_opacity}>RESPUESTA CORRECTA: {question.options.get(question.correct).map(String::as_str).unwrap_or("")}</text>
                <text x="960" y="835" text-anchor="middle" fill="#ffffff" font-family="DejaVu Sans" font-size="30" font-weight="700" opacity={reveal_opacity}>{e1}</text>
                <text x="960" y="880" text-anchor="middle" fill="#ffffff" font-family="DejaVu Sans" font-size="30" font-weight="700" opacity={reveal_opacity}>{e2}</text>
                <rect width="1920" height="1080" fill="#102d82" opacity={intro_opacity}/>
                <g opacity={intro_opacity}>
                    <text x="960" y="330" text-anchor="middle" fill="#ffe36a" font-family="DejaVu Sans" font-size="34" font-weight="900" letter-spacing="9">TELEINFORMATICA - PRIMER PARCIAL</text>
                    <text x="960" y="485" text-anchor="middle" fill="#ffffff" font-family="DejaVu Sans" font-size="92" font-weight="900">VAMOS CON</text>
                    <text x="960" y="595" text-anchor="middle" fill="#ffffff" font-family="DejaVu Sans" font-size="92" font-weight="900">TELEINFORMÁTICA!</text>
                    <text x="960" y="700" text-anchor="middle" fill="#dbeaff" font-family="DejaVu Sans" font-size="34" font-weight="800">PUEDES RESPONDER ESTE EXAMEN DE 20 PREGUNTAS?</text>
                    <text x="960" y="830" text-anchor="middle" fill="#ffe36a" font-family="DejaVu Sans" font-size="30" font-weight="900" letter-spacing="5">COMENZAMOS EN {timer_text} SEGUNDOS</text>
                </g>
                <rect width="1920" height="1080" fill="#091847" opacity={end_opacity}/>
                <g opacity={end_opacity}>
                    <text x="960" y="480" text-anchor="middle" fill="#ffe36a" font-family="DejaVu Sans" font-size="112" font-weight="900">FIN DEL QUIZ!</text>
                    <text x="960" y="580" text-anchor="middle" fill="#ffffff" font-family="DejaVu Sans" font-size="42" font-weight="800">HAS LLEGADO AL FINAL</text>
                </g>
            </svg>
        )
    }
}
