use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    // Read the arguments
    if args[1].as_str() == "--read" {
        let selected_page = read_mtf(&args[2], args[3].clone(), args[4].clone());
        let colored_text = coloring_page(selected_page);
        println!("{}", colored_text);
    }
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
        if language_select && language_buffer.concat() == language && n.to_string() == '\n'.to_string() {
            // Advances to the page number search after comfirming that's the correct language
            next_value = true;
        } else if language_select && language_buffer.concat() != language && n.to_string() == '\n'.to_string() {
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
        if next_value && n.to_string() == "\n".to_string() && page.pagenum_buffer.concat() == selected_page {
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
    return page.page_buffer
}


fn coloring_page(content: Vec<String>) -> String {
    let colored_text = content.concat()
        .replace("$#[bold]", "\x1b[1m")
        .replace("$#[underline]", "\x1b[4m")
        .replace("$#[end]", "\x1b[0m");
    return colored_text
}
