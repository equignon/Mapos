use std::path::PathBuf;
use quick_xml::events::Event;
use crate::Message;
use rfd::FileDialog;
use quick_xml::Reader;

fn check_project_struct(folder: &PathBuf) -> Option<PathBuf> {
    // Function that checks if required files are present. Pretty basic for now
    // TODO: add more checks

    let file = folder.join("MapsProject.xml");

    if file.exists() {
        Some(folder.join("MapsProject.xml"))
    } else {
        None
    }
}

pub(crate) fn load_project() -> Option<Message> {
    // Load Maps project folder
    let folder = FileDialog::new()
        .set_directory(".")
        .pick_folder()?;

    // Check if the directory contains the MapsProject.xml file
    let xml_path = check_project_struct(&folder)?;

    // XML parsing using quick-xml
    let mut reader = Reader::from_file(xml_path).ok()?;

    let mut buffer = Vec::new();

    loop {
        match reader.read_event_into(&mut buffer).ok()? {
            Event::Start(e) => {
                println!("Start element: {}", String::from_utf8_lossy(e.name().as_ref()));
            },
            Event::Text(e) => {
                println!("Text: {}", e.decode().ok()?);
            },
            Event::End(e) => {
                println!("End element: {}", String::from_utf8_lossy(e.name().as_ref()));
            },
            Event::Eof => break,
            _ => {}
        }

        buffer.clear();
    }

    Some(Message::AddMap(folder))
}