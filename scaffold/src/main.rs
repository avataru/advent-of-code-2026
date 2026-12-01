use std::env;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const LAST_DAY: u8 = 12;
const SESSION_FILE: &str = ".aoc-session";
const USER_AGENT: &str = "github.com/avataru/advent-of-code-2026 mihai@zaharie.ro";

// Day 1 unlocks at 2026-12-01 00:00 UTC-5 (= 05:00 UTC), as a Unix timestamp.
const AOC_START: u64 = 1_796_101_200;
const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

fn parse_day(arg: Option<&str>, max_day: u8) -> Result<u8, String> {
    match arg {
        None => {
            if max_day == 0 {
                Err("AoC has not started yet".to_string())
            } else {
                Ok(max_day)
            }
        }
        Some(text) => match text.parse::<u8>() {
            Ok(day) => {
                if (1..=max_day).contains(&day) {
                    Ok(day)
                } else {
                    if day > max_day && day <= LAST_DAY {
                        Err(format!("Day '{day}' is not available yet"))
                    } else {
                        Err(format!("Invalid day '{day}'"))
                    }
                }
            }
            Err(_) => Err(format!("Invalid day '{text}'")),
        },
    }
}

fn max_day_at(now_secs: u64) -> u8 {
    match now_secs.checked_sub(AOC_START) {
        None => 0,
        Some(elapsed) => {
            let unlocked = elapsed / SECONDS_PER_DAY + 1;
            unlocked.min(LAST_DAY as u64) as u8
        }
    }
}

fn current_max_day() -> u8 {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is set before 1970")
        .as_secs();

    max_day_at(now_secs)
}

fn day_folder(day: u8) -> String {
    format!("day{day:02}")
}

fn setup_day(day: u8) -> Result<(), String> {
    let folder = day_folder(day);

    if Path::new(&folder).exists() {
        return Err(format!("{folder} already exists"));
    }

    // Download before creating anything, so a failed download can't leave a
    // half-built folder behind (which would break every cargo command).
    let session = read_session()?;
    let input = download_input(day, &session)?;

    // A missing sample isn't fatal: warn, and keep the template's empty sample.txt.
    let sample = match download_sample(day, &session) {
        Ok(Some(sample)) => Some(sample),
        Ok(None) => {
            eprintln!("Warning: no <pre><code> block on the puzzle page; sample.txt left empty");
            None
        }
        Err(e) => {
            eprintln!("Warning: could not download the puzzle page ({e}); sample.txt left empty");
            None
        }
    };

    fs::create_dir_all(Path::new(&folder).join("src")).map_err(|e| e.to_string())?;

    for file in ["src/main.rs", "sample.txt", "Cargo.toml"] {
        fs::copy(Path::new("day00").join(file), Path::new(&folder).join(file))
            .map_err(|e| e.to_string())?;
    }

    let cargo_file_path = Path::new(&folder).join("Cargo.toml");
    let content = fs::read_to_string(&cargo_file_path).map_err(|e| e.to_string())?;
    let updated_content = rename_package(&content, &folder);
    fs::write(&cargo_file_path, updated_content).map_err(|e| e.to_string())?;

    let input_file_path = Path::new(&folder).join("input.txt");
    fs::write(&input_file_path, input).map_err(|e| e.to_string())?;

    if let Some(sample) = sample {
        let sample_file_path = Path::new(&folder).join("sample.txt");
        fs::write(&sample_file_path, sample).map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn rename_package(cargo_toml: &str, folder: &str) -> String {
    cargo_toml.replace("day00", folder)
}

fn day_url(day: u8) -> String {
    format!("https://adventofcode.com/2026/day/{day}")
}

fn read_session() -> Result<String, String> {
    let session = fs::read_to_string(SESSION_FILE).map_err(|e| e.to_string())?;

    if session.is_empty() {
        return Err(format!("Put your AoC session cookie in {SESSION_FILE}"));
    }

    Ok(session.trim_end().to_string())
}

fn download_input(day: u8, session: &str) -> Result<String, String> {
    fetch(&format!("{}/input", day_url(day)), session)
}

fn download_sample(day: u8, session: &str) -> Result<Option<String>, String> {
    let page = fetch(&day_url(day), session)?;
    Ok(extract_sample(&page))
}

/// GET a page from adventofcode.com, logged in with the session cookie.
fn fetch(url: &str, session: &str) -> Result<String, String> {
    let mut response = ureq::get(url)
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| e.to_string())?;

    response
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())
}

/// The sample is (almost always) the first `<pre><code>` block on the puzzle page.
/// Returns `None` if the page has no such block.
fn extract_sample(html: &str) -> Option<String> {
    const OPEN: &str = "<pre><code>";
    const CLOSE: &str = "</code></pre>";

    let start = html.find(OPEN)? + OPEN.len();
    let length = html[start..].find(CLOSE)?;
    let block = &html[start..start + length];

    Some(decode_entities(&strip_tags(block)))
}

/// Removes HTML tags such as `<em>` that AoC uses to highlight parts of a sample.
fn strip_tags(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut inside_tag = false;

    for c in html.chars() {
        match c {
            '<' => inside_tag = true,
            '>' if inside_tag => inside_tag = false,
            _ if !inside_tag => text.push(c),
            _ => {}
        }
    }

    text
}

/// Turns the HTML escapes AoC uses back into the characters they stand for.
/// `&amp;` goes last, so text like `&amp;lt;` correctly becomes `&lt;`, not `<`.
fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn run() -> Result<(), String> {
    let first_arg = env::args().nth(1);
    let day = parse_day(first_arg.as_deref(), current_max_day())?;
    setup_day(day)?;
    println!("Created {} with input", day_folder(day));

    Ok(())
}

fn main() {
    if let Err(msg) = run() {
        eprintln!("{msg}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made-up page in the same shape as an AoC puzzle page, so the tests never hit the server.
    const FAKE_PAGE: &str = "<main><article class=\"day-desc\"><h2>--- Day 1: Test ---</h2>\
        <p>For example:</p>\n<pre><code>1 2\n3 4\n</code></pre>\n\
        <p>Later, another block:</p>\n<pre><code>not the sample</code></pre></article></main>";

    #[test]
    fn sample_is_the_first_code_block() {
        assert_eq!(extract_sample(FAKE_PAGE), Some("1 2\n3 4\n".to_string()));
    }

    #[test]
    fn no_code_block_means_no_sample() {
        assert_eq!(extract_sample("<main><p>No code here</p></main>"), None);
    }

    #[test]
    fn unclosed_code_block_means_no_sample() {
        assert_eq!(extract_sample("<pre><code>1 2\n3 4"), None);
    }

    #[test]
    fn highlight_tags_are_removed() {
        let page = "<pre><code>a <em>b</em> c\n<em>d</em>\n</code></pre>";
        assert_eq!(extract_sample(page), Some("a b c\nd\n".to_string()));
    }

    #[test]
    fn html_entities_are_decoded() {
        let page = "<pre><code>x &lt; y &gt; z &amp; &quot;q&quot; &#39;s&#39;\n</code></pre>";
        assert_eq!(
            extract_sample(page),
            Some("x < y > z & \"q\" 's'\n".to_string())
        );
    }

    #[test]
    fn escaped_entity_is_decoded_only_once() {
        let page = "<pre><code>&amp;lt;\n</code></pre>";
        assert_eq!(extract_sample(page), Some("&lt;\n".to_string()));
    }

    #[test]
    fn day_url_has_no_zero_padding() {
        assert_eq!(day_url(7), "https://adventofcode.com/2026/day/7");
    }

    #[test]
    fn rename_package_changes_the_name() {
        let template = "[package]\nname = \"day00\"\nversion = \"0.1.0\"\n";
        let expected = "[package]\nname = \"day07\"\nversion = \"0.1.0\"\n";
        assert_eq!(rename_package(template, "day07"), expected);
    }

    #[test]
    fn day_folder_string() {
        assert_eq!(day_folder(2), "day02");
    }

    #[test]
    fn nothing_unlocked_before_start() {
        assert_eq!(max_day_at(AOC_START - 1), 0);
    }

    #[test]
    fn day_1_unlocks_at_start() {
        assert_eq!(max_day_at(AOC_START), 1);
    }

    #[test]
    fn day_2_unlocks_one_day_later() {
        assert_eq!(max_day_at(AOC_START + SECONDS_PER_DAY - 1), 1);
        assert_eq!(max_day_at(AOC_START + SECONDS_PER_DAY), 2);
    }

    #[test]
    fn capped_at_last_day_after_the_event() {
        assert_eq!(max_day_at(AOC_START + 365 * SECONDS_PER_DAY), LAST_DAY);
    }

    #[test]
    fn last_day_unlocks_on_time() {
        let last_unlock = AOC_START + (LAST_DAY - 1) as u64 * SECONDS_PER_DAY;
        assert_eq!(max_day_at(last_unlock - 1), LAST_DAY - 1);
        assert_eq!(max_day_at(last_unlock), LAST_DAY);
    }

    #[test]
    fn no_argument_defaults_to_latest_day() {
        assert_eq!(parse_day(None, 5), Ok(5));
    }

    #[test]
    fn no_argument_before_start_is_an_error() {
        assert_eq!(
            parse_day(None, 0),
            Err("AoC has not started yet".to_string())
        );
    }

    #[test]
    fn unlocked_day_is_accepted() {
        assert_eq!(parse_day(Some("3"), 5), Ok(3));
    }

    #[test]
    fn latest_day_is_accepted() {
        assert_eq!(parse_day(Some("5"), 5), Ok(5));
    }

    #[test]
    fn future_day_is_not_available_yet() {
        assert_eq!(
            parse_day(Some("6"), 5),
            Err("Day '6' is not available yet".to_string())
        );
    }

    #[test]
    fn day_zero_is_invalid() {
        assert!(parse_day(Some("0"), 5).is_err());
    }

    #[test]
    fn day_after_last_day_is_invalid() {
        assert_eq!(
            parse_day(Some("26"), LAST_DAY),
            Err("Invalid day '26'".to_string())
        );
    }

    #[test]
    fn non_number_is_invalid() {
        assert_eq!(
            parse_day(Some("abc"), 5),
            Err("Invalid day 'abc'".to_string())
        );
    }

    #[test]
    fn number_too_big_for_u8_is_invalid() {
        assert!(parse_day(Some("300"), 5).is_err());
    }

    #[test]
    fn day_url_is_built() {
        assert_eq!(day_url(123), "https://adventofcode.com/2026/day/123");
    }
}
