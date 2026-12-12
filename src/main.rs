use jiff;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode: Option<&String> = args.get(1);
    let mode: &str = match mode {
        Some(a) => a.as_str(),
        None => panic!("d requires an argument"),
    };

    // Unwrapping instead of properly handling errors, as there's not much we can do if any
    // of this fails anyway
    let d_folder_path = env::home_dir().unwrap().join(".d");

    match mode {
        // New;
        // Create a new note.
        "n" => {
            let now = jiff::ZonedDateTime::now();
            let note_path = d_folder_path
                .join(&now.date().to_string())
                .join(&(now.timestamp().as_nanosecond().to_string() + ".txt"));

            fs::create_dir_all(note_path.parent().unwrap()).unwrap();
            fs::write(
                d_folder_path.join("current.txt"),
                note_path.clone().into_string().unwrap(),
            )
            .unwrap();

            // Using status instead of spawn, because for some reason status will get it to the
            // terminal but spawn doesn't.
            Command::new(env::var("VISUAL").unwrap())
                .arg(note_path)
                .status()
                .unwrap();
        }
        // Current;
        // Return to the current note.
        "c" => {
            let note_path = PathBuf::from(
                str::from_utf8(
                    &fs::read(d_folder_path.join("current.txt"))
                        .expect("failed to read what the current note is"),
                )
                .unwrap(),
            );

            Command::new(env::var("VISUAL").unwrap())
                .arg(note_path)
                .status()
                .unwrap();
        }
        // Review;
        // Look over yesterday's notes.
        // (List files in yesterday's folder, cat them together with some basic formatting, send to less.)
        "r" => {
            let yesterday = jiff::ZonedDateTime::now().date().yesterday().unwrap();
            let yesterday_path: PathBuf = d_folder_path.join(&yesterday.to_string());
            let mut note_paths: Vec<PathBuf> = Vec::new();
            for entry in fs::read_dir(yesterday_path).expect("failed to read yesterday's directory")
            {
                note_paths.push(entry.unwrap().path())
            }

            let mut screen = String::new();
            for note_path in note_paths {
                screen.push_str(note_path.file_name().unwrap().to_str().unwrap());
                screen.push_str(":\n\n");
                screen.push_str(str::from_utf8(&fs::read(&note_path).unwrap()).unwrap());
                screen.push_str("\n--------------------------------------------------------------------------------\n\n");
            }

            // Because we have to use status and not spawn to have it reach the terminal, we have to
            // use a temp file instead of piping to stdin. Piping to stdin requires a handle, which
            // you can't get w/ status.
            fs::write("/tmp/d-screen-tempfile", screen).unwrap();
            Command::new("less")
                .arg("/tmp/d-screen-tempfile")
                .status()
                .unwrap();
        }
        _ => panic!("valid arguments are \"n\", \"c\", and \"r\""),
    };
}
