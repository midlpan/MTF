use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args[1].as_str() == "--read" {
        let selected_page = read_mtf(&args[2], args[3].clone(), args[4].clone());
        println!("{}", selected_page.concat());
    }
}

fn read_mtf(file: &String, language: String, page: String) -> Vec<String> {
    let open_file = fs::read_to_string(file);
    let mut minus_counter: u8 = 0;
    let mut save_page: bool = false;
    let mut page_buffer: Vec<String> = Vec::new();
    let mut next: bool = false;
    let mut pagenum_buffer: Vec<String> = Vec::new();
    let mut language_select: bool = false;
    let mut language_buffer: Vec<String> = Vec::new();
    let mut already_inapage: bool = false;
    // Verify language
    for n in open_file.unwrap().chars() {

        if language_select && language_buffer.concat() == language && n.to_string() == '\n'.to_string() {
            next = true;
        } else if language_select && language_buffer.concat() != language && n.to_string() == '\n'.to_string() {
            minus_counter = 0;
        }

       // Verify Page Number
        if next && n.is_numeric() {
            pagenum_buffer.push(n.to_string());
        } 


        if next && n.to_string() == "\n".to_string() && pagenum_buffer.concat() == page {
            save_page = true;
            next = false;
        }

        if n.to_string() == "-".to_string() {
            minus_counter += 1;
        } else if language_select {
            language_buffer.push(n.to_string());
        } else {
            minus_counter=0;
        }

        if save_page {
            page_buffer.push(n.to_string());
            already_inapage = true;
        }

        if n.to_string() == "\n".to_string() {
            language_buffer.clear();
            pagenum_buffer.clear();
        }

        if !already_inapage && minus_counter == 3 {
            language_select = true;
        } else if already_inapage && minus_counter == 3 {
            return page_buffer; 
        }
         
    }
    return page_buffer
}
