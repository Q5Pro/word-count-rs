//! word-count-rs: Gelişmiş metin istatistikleri hesaplayan komut
//! satırı aracı. Kelime/karakter/cümle/paragraf sayısı, okuma süresi
//! tahmini ve en sık kullanılan kelimeleri gösterir.
//!
//! Kullanım:
//!     word-count-rs metin.txt
//!     word-count-rs metin.txt --top-words 10
//!     echo "merhaba dünya" | word-count-rs --stdin
//!     word-count-rs metin.txt --wpm 250    # okuma hızını özelleştir

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process;

struct TextStats {
    char_count: usize,
    char_count_no_spaces: usize,
    word_count: usize,
    sentence_count: usize,
    paragraph_count: usize,
    average_word_length: f64,
}

fn analyze_text(text: &str) -> TextStats {
    let char_count = text.chars().count();
    let char_count_no_spaces = text.chars().filter(|c| !c.is_whitespace()).count();

    let words: Vec<&str> = text.split_whitespace().collect();
    let word_count = words.len();

    let total_word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let average_word_length = if word_count > 0 {
        total_word_chars as f64 / word_count as f64
    } else {
        0.0
    };

    let mut sentence_count = 0;
    let mut prev_was_terminator = false;
    for c in text.chars() {
        let is_terminator = c == '.' || c == '!' || c == '?';
        if is_terminator && !prev_was_terminator {
            sentence_count += 1;
        }
        prev_was_terminator = is_terminator;
    }

    let paragraph_count = text
        .split("\n\n")
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .count();

    TextStats {
        char_count,
        char_count_no_spaces,
        word_count,
        sentence_count,
        paragraph_count: paragraph_count.max(if word_count > 0 { 1 } else { 0 }),
        average_word_length,
    }
}

fn estimate_reading_time(word_count: usize, words_per_minute: f64) -> (u32, u32) {
    let total_minutes = word_count as f64 / words_per_minute;
    let minutes = total_minutes.floor() as u32;
    let seconds = ((total_minutes - minutes as f64) * 60.0).round() as u32;
    (minutes, seconds)
}

fn normalize_word(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for word in text.split_whitespace() {
        let normalized = normalize_word(word);
        if normalized.is_empty() || normalized.chars().count() < 3 {
            continue;
        }
        *counts.entry(normalized).or_insert(0) += 1;
    }

    let mut sorted: Vec<(String, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    sorted.truncate(n);
    sorted
}

fn print_help() {
    println!("word-count-rs — gelişmiş metin istatistikleri aracı");
    println!();
    println!("Kullanım:");
    println!("  word-count-rs <dosya.txt> [--top-words <N>] [--wpm <hız>]");
    println!("  echo \"metin\" | word-count-rs --stdin");
    println!();
    println!("Seçenekler:");
    println!("  --top-words <N>   En sık kullanılan N kelimeyi göster (varsayılan: 5)");
    println!("  --wpm <hız>       Okuma hızı tahmini için dakikadaki kelime sayısı (varsayılan: 200)");
    println!("  --stdin           Girdiyi stdin'den oku");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        process::exit(if args.is_empty() { 1 } else { 0 });
    }

    let mut file_path: Option<String> = None;
    let mut top_n = 5;
    let mut wpm = 200.0;
    let mut use_stdin = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--top-words" => {
                if let Some(v) = args.get(i + 1) {
                    top_n = v.parse().unwrap_or(5);
                    i += 1;
                }
            }
            "--wpm" => {
                if let Some(v) = args.get(i + 1) {
                    wpm = v.parse().unwrap_or(200.0);
                    i += 1;
                }
            }
            "--stdin" => use_stdin = true,
            other => {
                if file_path.is_none() {
                    file_path = Some(other.to_string());
                }
            }
        }
        i += 1;
    }

    let text = if use_stdin {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).unwrap_or_else(|e| {
            eprintln!("Stdin okunamadı: {}", e);
            process::exit(1);
        });
        buf
    } else if let Some(path) = &file_path {
        fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("Hata: '{}' okunamadı: {}", path, e);
            process::exit(1);
        })
    } else {
        eprintln!("Hata: Bir dosya belirtmelisiniz veya --stdin kullanmalısınız.");
        process::exit(1);
    };

    let stats = analyze_text(&text);
    let (read_min, read_sec) = estimate_reading_time(stats.word_count, wpm);

    println!("📊 word-count-rs\n");
    println!("Karakter sayısı (boşluklu):    {}", stats.char_count);
    println!("Karakter sayısı (boşluksuz):   {}", stats.char_count_no_spaces);
    println!("Kelime sayısı:                 {}", stats.word_count);
    println!("Cümle sayısı:                  {}", stats.sentence_count);
    println!("Paragraf sayısı:               {}", stats.paragraph_count);
    println!("Ortalama kelime uzunluğu:      {:.1} karakter", stats.average_word_length);
    println!("Tahmini okuma süresi:          {} dk {} sn (dakikada {:.0} kelime hızında)", read_min, read_sec, wpm);

    let words = top_words(&text, top_n);
    if !words.is_empty() {
        println!("\nEn sık kullanılan kelimeler (3+ harfli):");
        for (word, count) in words {
            println!("  {:<20} {}", word, count);
        }
    }
}
