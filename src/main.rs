use std::env;
use std::process;
use std::fs;
use std::io;
use std::io::Error;
use std::io::Write;
use std::collections::HashMap;

/*
 * splice lines ending in a backslash
 */
fn splice_lines(src : String) -> String {
    
    if src.len() == 0 {
        println!("The file was empty");
        process::exit(1);
    }

    let mut spliced = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();
    let mut owed_newline : bool = false;
        
    while let Some(c) = chars.next() 
    {
        // put newline after splice unless it's the last line
        if c == '\n' && owed_newline && !chars.peek().is_none()
        {
            owed_newline = false;
            spliced.push('\n');
        }
        // check for backslash-newline typo
        // in gcc, it still splices the line, but I'm not sure i want to do that
        if c == '\\' && chars.peek() == Some(&' ') 
        {
            println!("\x1b[93mWarning, space after backslash.\x1b[0m");
        }
        // splice lines and maintain newline
        if c == '\\' && chars.peek() == Some(&'\n') 
        {
            chars.next();
            owed_newline = true;
            continue;
        } else {
            spliced.push(c);
        }
    }
    spliced.shrink_to_fit();
    spliced
}

/*
 * this function takes in a string from
 *  -D name
 *  -Dname
 *  --define-macro=name
 *  --define-macro name
 *  -D name=definition 
 *  -Dname=definition 
 *  --define-macro=name=definition
 *  --define-macro name=definition
 *
 *  and composes a tupple corresponding to the key value pair
 *  for lone defines, (key, true) is sufficient
 */
fn get_name_def (name_def : &str) -> (String, String) {
   
    let mut name : String = String::with_capacity(name_def.len());
    let mut definition : String = String::with_capacity(name_def.len());
    let mut reached_hashtag : bool = false;

    for c in name_def.chars() 
    {
        if c == '=' 
        {
            reached_hashtag = true;
            continue;
        }
        if !reached_hashtag 
        {
            name.push(c);
        }
        else
        {
            definition.push(c);
        }
    }
    if name.len() == 0
    {
        println!("Missing macro parameter(s)");
        process::exit(1);
    }

    if definition.len() == 0
    {
        return (name, "true".to_string())
    }
    else
    {
        return (name, definition);
    }
}
fn get_cc_def(args : &[String], defines : &mut HashMap<String, String>) {

    /* Need :   -D name
     *          -Dname
     *          --define-macro=name
     *          --define-macro name
     *          -D name=definition 
     *          -Dname=definition 
     *          --define-macro=name=definition
     *          --define-macro name=definition
     *          -U name
     *          -Uname
     *          --undefine-macro=name
     *          --undefine-macro name
     *
     * For each of these, if the commandline construction is a pair
     * ie -DsexGaming=meow then, the pair (sexGaming, meow) is added
     * to the dictionary with the defines. In the case of a lone key,
     * it is set to true as (solitaryKey, True)
     */
    let args_length : usize = args.len();
    let mut i : usize = 2;
    while i < args_length {
        // address of current arg
        let s : &String = &args[i]; 
        match s.as_str() {
            "-U" | "--undefine-macro" => {
                if i + 1 < args_length
                { 
                    if defines.contains_key(&args[i + 1])
                    {
                        defines.remove(&args[i + 1]);
                        i += 1;
                    }
                    else
                    {
                        println!("Error, cannot find macro to undefine.");
                        process::exit(1);
                    }
                } 
                else 
                {
                    println!("No macro specified for undefine.");
                    process::exit(1);
                }
            }
            "-D" | "--define-macro" => {
                if i + 1 < args_length 
                {
                    let (name, def) = get_name_def(&args[i + 1]);
                    defines.insert(name, def);
                    i += 1;
                } 
                else
                {
                    println!("Error defining macro, check that all parameters where specified");
                    process::exit(1);
                }
            }
            _ if s.starts_with("--undefine-macro=") => {
                let name : String = s["--undefine-macro=".len()..].to_string();
                if defines.contains_key(&name)
                {
                    defines.remove(&name);
                    i += 1;
                }
                else
                {
                    println!("Error, cannot find macro to undefine.");
                    process::exit(1);
                }
            }
            _ if s.starts_with("-U") => {
                let name : String = s["-U".len()..].to_string();
                if defines.contains_key(&name)
                {
                    defines.remove(&name);
                    i += 1;
                }
                else
                {
                    println!("Error, cannot find macro to undefine.");
                    process::exit(1);
                }
            }
            _ if s.starts_with("--define-macro=") => {
                let (name, def) = get_name_def(&s["--define-macro=".len()..]);
                defines.insert(name, def);
            }
            _ if s.starts_with("-D") => {
                let (name, def) = get_name_def(&s["-D".len()..]);
                defines.insert(name, def);
            }
            //fuck off
            _ => {
                println!("Wrong syntax or parsing error of comand line (un)defines");
                process::exit(1);
            }
        } 
        i += 1;
    }
}

fn remove_comments(src : &str) -> String {
    let mut clean_src : String = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();
    let mut string_literal : u8 = 0;

    while let Some(c) = chars.next() 
    {
        // check if in string literal, if so, streat as reg char
        if c == '"' { string_literal += 1; }
        if string_literal % 2 == 1 
        {
            clean_src.push(c);
            continue; 
        }

        if c == '/' && chars.peek() == Some(&'/') 
        {
            chars.next();
            while chars.peek() != Some(&'\n') 
            {
                chars.next();
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') 
        {
            chars.next();
            while let Some(next_c) = chars.next() 
            {
                if next_c == '*' && chars.peek() == Some(&'/') 
                {
                    chars.next();
                    break;
                }
            }
            continue;
        }
        clean_src.push(c);
    }
    clean_src
}

fn get_destination(src : &str) -> String
{
    let mut acc = String::with_capacity(src.len());
    let mut accumulating : bool = false;
    for c in src.chars()
    {
        
        if c != ' ' && c != '\n' && c != '\t' && c != '>' && c != '"'
        {
            acc.push(c);
            accumulating = true;
        }
        else if accumulating
        {
            break;
        }
    }
    return acc;
}
// match first word ignoring whitespaces and tabulations
fn first_word_is(src : &str, to_match : String) -> bool
{
    let mut acc : String = String::with_capacity(src.len());
    let mut accumulating : bool = false;
    for c in src.chars()
    {
        if c != ' ' && c != '\t'
        {
            acc.push(c);
            accumulating = true;
        }
        else if accumulating
        {
            break;
        }
    }
    //println!("The words to match are : \'{}\' and \'{}\'", acc, to_match);

    if acc == to_match
    {
       return true;
    }
    else
    {
       return false;
    }
}

// include header files before tokenising
fn include_headers(src : &String) -> String
{
    // local and default include directories
    let include_path : String = "/usr/include/".to_string();
    let current_path : String = env::current_dir().expect("/").display().to_string();
    //println!("The current path is {}", current_path);
    // analyse each line for includes and handle file inclusion
    let mut include_src : String = String::with_capacity(src.len());
    let mut lines = src.lines();
    while let Some(l) = lines.next()
    {
        //if l.starts_with("#include")
        let trimmed = l.trim_start();
        if first_word_is(&trimmed, "#include".to_string())
        {
            let destination : String = get_destination(&trimmed["#include".len()..]);
            // set local / global include dir prefix accordingly
            let mut full_include_path : String;
            if destination.starts_with("<")
            {
                full_include_path = include_path.clone();
            }
            else
            {
                full_include_path = current_path.clone();
            }
            full_include_path.push_str(&("/".to_owned() + &destination)); //&("/".to_owned() + 
            println!("The full path is {}", full_include_path);
            // fetch from filesystem
            let include_str : Result<String, Error> = fs::read_to_string(full_include_path);
            // recursively add the included file by checking for includes in itself
            // this will blow up for circular dependencies
            match include_str {
                Ok(ref result) => include_src.push_str(&include_headers(&result)),
                Err(e) => {
                    println!("Error opening file : {}", e);
                    process::exit(1);
                }
            }
        }
        else
        {
            include_src.push_str(&(l.to_owned() + "\n"));
        }
    }
    return include_src; 
}

// break down source file into tokens and trailing chars
fn tokenise(src : &mut String) -> Vec<(String, String)>
{
    let operators : Vec<(String)> = ("(", ")", "[", "]", "<", ">", "-",
                                    "+", "*", "&", "/", "%", ";", ".",
                                    "{", "}", ",", "=", "!", "~", "^",
                                    "?", ":", "|");
    // token string array for 10k words
    let mut tokens : Vec<(String, String)> = Vec::with_capacity(10000);
    // tokenise string
    let mut lines = src.lines();
    // for every line, form a pairs (token, trailer) for the chars
    // the trailer doesn't really matter for tokenising, but it's useful for
    // displaying in a pretty way after preprocessing
    while let Some(l) = lines.next()
    {
        let mut token : String = String::with_capacity(l.len());
        let mut trailer : String = String::with_capacity(l.len());
        let mut trailing : bool = false;
        //println!("Reached here");
        let mut lines = l.chars();
        while let Some(c) = lines.next()
        {
            if c != ' ' && c != '\n' && c != '\t'
            {
                // this adds & resets the pair
                if trailing
                {
                    trailing = false;
                    tokens.push((token.clone(), trailer.clone()));
                    token.clear();
                    trailer.clear();
                }
                // check for operators
                if operators.contains(c)
                {
                    // push previous pair
                    token.clear();
                    trailer.clear();
                    tokens.push((token.clone(), trailer.clone()));
                    // force operator as solo token
                    token.push(c);
                    tokens.push((token.clone(), trailer.clone()));
                    token.clear();
                }
                else
                {
                    token.push(c);
                }
            }
            else
            {
                trailing = true;
                trailer.push(c);
            }
        }
        trailer.push_str("\n");
        tokens.push((token.clone(), trailer.clone()));
    }
    return tokens;
}
// recursively resolve macros
fn resolve_simple_macro(word : String, defines : Vec<(String, String)>) -> String
{
    if defines.contains(word)
    {
        return resolve_simple_macro(defines(word));
    }
    else
    {
        return word;
    }
}
// accumulate true block into acc, 
// block selector is true if the first block is the one to pick
// this funcion must keep track of nested conditionals
fn get_block(&mut acc : Vec<(String, String)>,
            feed : Vec<(String, String)>,
            i : u32,
            block_selector : bool) -> u32
{
    let mut j : u32 = i;
    // skip first line
    while (feed[j].1.contains('\n') == false) { j += 1; }
    // keep depth counter, only break for depth == 0 && (token == #endif)
    let mut depth : u16 = 0;
    let mut else_encountered : bool = false;
    while ( !(depth == 0 && feed[j].0 == "#endif") )
    {
        // update depth
        if feed[j].0 == "#endif"
        {
            depth -= 1;
        }
        else if (feed[j].0 == "#if") || (feed[j].0 == "#ifdef")
        {
            depth += 1;
        }
        // else_encountered = depth == 0 && token == #else/#elif
        if depth == 0 && (feed[j].0 == "#else" || feed[j].0 == "#elif") 
        {
            else_encountered = true;
        };
        // copy control = block_selector^else_encountered
        if block_selector ^ else_encountered == true { acc.push(feed[j]); }
        j += 1;
    }
    // skip last line
    while (feed[j].1.contains('\n') == false) { j += 1; }
    return j;
}

// This function does quite a few things.
// It expands macros, and resolves conditionals
fn macros_and_conds(&mut tokens : Vec<(String, String)>,
                    &mut defines : HashMap<String, String>)
                    -> Vec<(String, String)>
{
    let mut fin : Vec<(String, String)> = Vec::with_capacity(10000);
    let mut acc : Vec<(String, String)> = Vec::with_capacity(10000);
    let mut i : u32 = 0;
    let mut feed : Vec<(String, String)> = tokens;
    
    //feed = acc.append(feed.clone().split_off(i));
    //i = 0;

    while i < feed.len()
    {
        if defines.contains(word)
        {
            fin.push( (defines.(word), trailer) );
        }
        else
        {
            let (word, trailer) : (String, String) = feed[i]
            match word
            {
                "#ifdef" => {
                    let mac : (String, String) = feed[i + 1];
                    // get tokens until end of true block
                    // get index for splitting
                    // point feed to right side
                    // get block ignores the delimitor lines
                    // #ifdef sex
                    //      aaaa
                    // #else
                    //      bbbb
                    // #endif
                    // acc = (aaaa && sex) || (bbbb && !sex)
                    // spli_index = i + 5
                    let split_index : u32 = get_block(&mut acc, feed, i, defines.contains(mac.0)); 
                    fin = fin.append(acc.clone());
                    feed = acc.append(feed.clone().split_off(split_index));
                    i = 0;
                }
                _ => {}
            }
        }
    }

    // for every token available, first check if it's a macro to resolve
//    while let (word, trailer) : (String, String) = tokens.next()
//    {
//        if trailer.contains("\n")
//        {
//            lines += 1;
//        }
//
//        // TODO : REWORK FOR FUNCTION MACROS & va_arg macros
//        if defines.contains(word)
//        {
//            fin.push( (defines.(word), trailer) );
//        }
//        else
//        {
//            if trailer.contains('\n') { lines += 1; }
//            match word.as_str
            //{
                // define new macro :
                // - reg macro (value, or true)
                // - func macro (static arg, or va arg)
//                "#define" => {
//                    // get tokens until end on line
//                    let mut acc : Vec<(String, String)> = Vec::with_capacity(10000);
//                    while let next_token = tokens.next()
//                    {
//                        acc.push(next_token);
//                        if next_token.1.contains('\n')
//                        {
//                            break;
//                        }
//                    }
//                    handle_define(acc)
//                }

//                "#ifdef" => {
//                    let next = tokens.next()
//                    if handle_ifdef(next) == true
//                    {
//                        do
//                        {
//                            if next.1.contains('\n')
//                            {
//                                break;
//                            }
//                        } while next = tokens.next();
//                        
//                    }
//                }
//                _ => {
//                    _final.push_str(word);
//                    _final.push_str(trailer);
//                }
//            }
//        }

    
    return fin;
}
fn main() 
{
    let args : Vec<String> = env::args().collect();    
    
    if !(args.len() > 1) 
    {
        println!("No arguments provided");
        process::exit(1);
    }

    let given_src : String = env::args().nth(1).expect("No path given for the source");
    let path = std::path::PathBuf::from(given_src);
    println!("The path is {:?}", path);

    let contents : Result<String, Error> = fs::read_to_string(path);
    match contents 
    {
        Ok(ref result) => println!("The contents of the file are :\n{}", result),
        Err(e) => {
            println!("Error opening file : {}", e);
            process::exit(1);
        }
    }

    // splice lines
    let spliced_src : String = splice_lines(contents.unwrap());
    println!("The spliced source is :\n{}", spliced_src);

    // remove comments
    let clean_src : String = remove_comments(&spliced_src);
    println!("The clean source is :\n{}", clean_src);
    
    // get comand line defines
    let mut define_map : HashMap<String, String> = HashMap::new();
    get_cc_def(&args, &mut define_map);
    for (k, v) in &define_map
    {
        println!("{k} : {v}");
    }

    // add includes
    let mut included_src : String = include_headers(&clean_src);
    println!("The file after the includes is {}", included_src);
    
    // tokenise
    let tokens : Vec<(String, String)> = tokenise(&mut included_src);
    println!("\nThe tokens array is {} tokens long", tokens.len());
    for t in &tokens
    {
        print!("{}, ", t.0);
        print!("{}, ", t.1);
        // i don't want to know why this is necessary
        io::stdout().flush().unwrap(); 
    }
    println!();

//    println!("Or, in full : ");
//    for t in &tokens
//    {
//        print!("{}", t.0);
//        print!("{}", t.1);
//        // i don't want to know why this is necessary
//        //io::stdout().flush().unwrap(); 
//    }
    
    // start preprocessing
    let final_src : String = macros_and_conds(&mut tokens, &mut define_map);
    //println!("{}", final_src);
    
    process::exit(0);
}
