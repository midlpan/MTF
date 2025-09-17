use regex::Regex;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    // Read the arguments
    if args[1].as_str() == "--read" {
        let selected_page = read_mtf(&args[2], args[3].clone(), args[4].clone());
        let colored_text = color_page(selected_page);
        let linked_page = files_link(colored_text);
        println!("{}", linked_page);
    } else if args[1].as_str() == "--seek" {
        let metadata = read_metadata(&args[2].clone());
        println!("{}", metadata.concat());
    } else if args[1].as_str() == "--help" {
        print_help();
    } else if args[1].as_str() == "--version" {
        print_version();
    } else if args[1].as_str() == "-h" {
        print_help();
    }
}

fn print_version() {
    println!("mtf version - 0.1.1");
}

/// All the page relatede things
#[derive(PartialEq)]
struct Page {
    /// If's true starts save the characters on a buffer
    save_page: bool,
    /// It's the place to save the characters when save_page is true
    page_buffer: Vec<String>,
    /// The Buffer where page numbers should be saved before being selected
    pagenum_buffer: Vec<String>,
    /// If's true tell the code to stop when see other pages
    already_inapage: bool,
}

/// All the metadata relatede things
#[derive(PartialEq)]
struct Metadata {
    /// If's true starts save the characters on a buffer
    save_metadata: bool,
    /// It's the place to save the characters when save_metadata is true
    metadata_buffer: Vec<String>,
    /// The Buffer where page numbers should be saved before being selected
    metadata_opt_buffer: Vec<String>,
    /// If's true tell the code to stop when see other pages
    already_inmetadata: bool,
}

/// Read the MTF document
fn read_mtf(file: &String, language: String, selected_page: String) -> Vec<String> {
    let open_file = fs::read_to_string(file);
    let mut minus_counter: u8 = 0;
    let mut next_value: bool = false;
    let mut language_select: bool = false;
    let mut language_buffer: Vec<String> = Vec::new();
    let mut page = Page {
        save_page: false,
        page_buffer: Vec::new(),
        pagenum_buffer: Vec::new(),
        already_inapage: false,
    };

    // Verify the language
    for n in open_file.unwrap().chars() {
        if language_select
            && language_buffer.concat() == language
            && n.to_string() == '\n'.to_string()
        {
            // Advances to the page number search after comfirming that's the correct language
            next_value = true;
        } else if language_select
            && language_buffer.concat() != language
            && n.to_string() == '\n'.to_string()
        {
            // Reset the counter if finds a character that's not '-'
            minus_counter = 0;
        }

        // Verify if is the correct page number
        if next_value && n.is_numeric() {
            // If is right push the n value to the page.pagenum_buffer
            // to be checked after a '\n'
            page.pagenum_buffer.push(n.to_string());
        }

        // Verify if is the correct page
        if next_value
            && n.to_string() == "\n".to_string()
            && page.pagenum_buffer.concat() == selected_page
        {
            page.save_page = true;
            next_value = false;
        }

        //  If n = "-" increase by 1 the minus counter
        //  if not decreases to 0 the counter.
        if n.to_string() == "-".to_string() {
            minus_counter += 1;
        } else if language_select {
            // If is true push the n value to the language_buffer
            // to be checked after a '\n'
            language_buffer.push(n.to_string());
            minus_counter = 0;
        } else {
            minus_counter = 0;
        }

        // If page.save_page is true
        // Initialize the page.page_buffer with the n value
        // and sing true over the page.alread_inapage
        if page.save_page {
            page.page_buffer.push(n.to_string());
            page.already_inapage = true;
        }

        if n.to_string() == "\n".to_string() {
            language_buffer.clear();
            page.pagenum_buffer.clear();
        }

        if !page.already_inapage && minus_counter == 3 {
            language_select = true;
        } else if page.already_inapage && minus_counter == 3 {
            return page.page_buffer;
        }
    }
    // Returns the actual page content
    return page.page_buffer;
}

/// Read the metadata
fn read_metadata(file: &String) -> Vec<String> {
    let open_file = fs::read_to_string(file);
    let mut twopoint_counter: u8 = 0;
    let mut metadataopt_select: bool = false;
    let mut metadataopt_buffer: Vec<String> = Vec::new();
    let mut metadata = Metadata {
        save_metadata: false,
        metadata_buffer: Vec::new(),
        metadata_opt_buffer: Vec::new(),
        already_inmetadata: false,
    };

    // Verify the language
    for n in open_file.unwrap().chars() {
        // Secides when the metadata text should stop
        if metadataopt_select
            && metadataopt_buffer.concat() == "end"
            && n.to_string() == '\n'.to_string()
        {
            break;
        }

        if metadataopt_select
            && metadataopt_buffer.concat() == "metadata"
            && n.to_string() == '\n'.to_string()
        {
            // Advances to the metadata text
            metadata.save_metadata = true;
        } else if metadataopt_select
            && metadataopt_buffer.concat() != "metadata"
            && n.to_string() == '\n'.to_string()
        {
            // Reset the counter if finds a character that's not ':'
            twopoint_counter = 0;
        }

        //  If n = ":" increase by 1 the minus counter
        //  if not decreases to 0 the counter.
        if n.to_string() == ":".to_string() {
            twopoint_counter += 1;
        } else if metadataopt_select {
            // If is true push the n value to the metadataopt_buffer
            // to be checked after a '\n'
            metadataopt_buffer.push(n.to_string());
            twopoint_counter = 0;
        } else {
            twopoint_counter = 0;
        }

        // If metadata.save_metadata is true
        // Initialize the metadata.page_buffer with the n value
        // and sing true over the metadata.alread_inapage
        if metadata.save_metadata {
            metadata.metadata_buffer.push(n.to_string());
            metadata.already_inmetadata = true;
        }

        if n.to_string() == "\n".to_string() {
            metadataopt_buffer.clear();
            metadata.metadata_opt_buffer.clear();
        }

        if !metadata.already_inmetadata && twopoint_counter == 3 {
            metadataopt_select = true;
        } else if metadata.already_inmetadata && twopoint_counter == 3 {
            return metadata.metadata_buffer;
        }
    }
    metadata.metadata_buffer
}

/// Add color efects to the text with ANSI escape codes
fn color_page(content: Vec<String>) -> String {
    let mut colored_text = content
        .concat()
        .replace("$#[bold]", "\x1b[1m")
        .replace("$#[underline]", "\x1b[4m")
        .replace("$#[end]", "\x1b[0m");
    // Create the regex to capture RGB codes in the text
    let rgb_regex = Regex::new(r"\$#\[rgb\([0-9]{3}, [0-9]{3}, [0-9]{3}\)\]").unwrap();
    let binding = colored_text.clone();
    // Captures all RGB codes
    let mut rgb_matches = rgb_regex.captures_iter(&binding);
    // Deals with RGB codes by replacing them with ANSI escape codes
    loop {
        match rgb_matches.next() {
            Some(rgb_select) => {
                let rgb_tag = rgb_select
                    .get(0)
                    .unwrap()
                    .as_str()
                    .replace("$#[rgb(", "\x1b[38;2;")
                    .replace(")]", "m")
                    .replace(", ", ";");
                colored_text = colored_text.replace(rgb_select.get(0).unwrap().as_str(), &rgb_tag);
            }
            None => return colored_text,
        }
    }
}

fn files_link(content: String) -> String {
    // Create the regex to capture file links in the text
    let link_regex = Regex::new(r"\[\[(.*?)\]\]").unwrap();
    let binding = content.clone();
    // Captures all file links
    let mut links_matches = link_regex.captures_iter(&binding);
    let mut addlinked_content = content.clone();
    loop {
        match links_matches.next() {
            Some(link_select) => {
                let link_tag = link_select
                    .get(0)
                    .unwrap()
                    .as_str()
                    .replace("[[", "\x1b[1m\x1b[4m\x1b[31;34m")
                    .replace("]]", "\x1b[0m");
                addlinked_content = content.replace(link_select.get(0).unwrap().as_str(), &link_tag);
            }
            None => return addlinked_content,
        };
    }
}

fn print_help() {
    println!("
        A way to read MTF files

        Usage: mtf [OPTION] [FILE]...

        Arguments:
            mtf [OPTION] [FILE] [LANGUAGE] [PAGE]

        Options:
            --read              Read a MTF file and display the content by the page and language selected.
            --seek              Read the metadata part of the MTF file.
            -h|--help           Display this message.
            --version           Display the version of the program.
        ")
}
