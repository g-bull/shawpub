
// SPDX-FileCopyrightText: 2026 Geoff Bull
// SPDX-License-Identifier: MIT

use std::collections::HashSet;
use std::collections::HashMap;
use std::sync::Arc;

use std::sync::LazyLock;
use regex::Regex;

use smartypants::smartypants;
//use smartypants::{Backticks, Dashes, SmartyPants};


use crate::config::words::WordMap;

use spacy::matcher::PhraseMatcher;
//use spacy::tokenizer::compile_infix_regex; // or Tokenizer::with_infixes depending on module visibility
use spacy::tokenizer::{Tokenizer, TokenizerConfig};


static ORDINAL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?i)([0-9]+(?:[, .]?[0-9]+)*)(st|nd|rd|th|s)$").unwrap()
});

//let b: HashSet<i32> = [3, 4, 5].iter().cloned().collect();


pub struct Transliterator<'a> {
    nlp: spacy::Language,
    phrase_matcher: PhraseMatcher,
    dict: WordMap,
    constructed_words: HashMap<&'a str, &'a str>,
    unknown_words: HashSet<&'a str>,
    namer_dot_ents: HashSet<&'a str>,
    s_follows: HashSet<char>,
    uhz_follows: HashSet<char>,
    consonants: HashSet<char>,
    contraction_start: HashMap<&'a str, &'a str>,
    contraction_end: HashMap<&'a str, &'a str>,
    prefixes: HashMap<&'a str, &'a str>,
    suffixes: HashMap<&'a str, &'a str>,
    affixes: HashMap<&'a str, &'a str>,
    ordinal_suffixes: HashMap<&'a str, &'a str>,
    // Words that sometimes change spelling before 'to'
    have_to: HashMap<&'a str, &'a str>,
    vbd_to: HashMap<&'a str, &'a str>,
    before_to: HashMap<&'a str, &'a str>,

}

impl<'a> Transliterator<'a> {

// Fn(&mut Doc, usize, &[Match])

    pub fn new(words: WordMap, phrases: Vec<String>) -> Result<Self, Box<dyn std::error::Error>> {

        let  s_follows: HashSet<char> = ['𐑐', '𐑑', '𐑒', '𐑓', '𐑔'].iter().cloned().collect();
        let  uhz_follows: HashSet<char> = ['𐑕', '𐑖', '𐑗', '𐑟', '𐑠', '𐑡'].iter().cloned().collect();
        let  z_follows: HashSet<char> = ['𐑚', '𐑛', '𐑜', '𐑝', '𐑞', '𐑙', '𐑤', '𐑥', '𐑯', '𐑸', '𐑹', '𐑺', '𐑻', '𐑼', '𐑽'].iter().cloned().collect();
        let  consonants: HashSet<char> = [&s_follows, &uhz_follows, &z_follows]
            .into_iter().flatten().copied().collect(); // Union of the three sets.
        // These chars never end a word (except for initialisms): '𐑣', '𐑢', '𐑘', '𐑮'.



        let mut nlp = spacy::load_with("models/en_core_web_sm",
                                &vec!["parser", "lemmatizer", "textcat"])?;
        // Define the phrase to match
        let phrase_patterns: Vec<spacy::Doc> = phrases.iter().map(|phrase| nlp.make_doc(phrase)).collect::<Vec<_>>();
        let mut phrase_matcher  = PhraseMatcher::with_attr(nlp.vocab(), spacy::attrs::LOWER);

        let add_span_callback = Arc::new(|doc: &mut spacy::Doc, match_index: usize, matches: &[spacy::matcher::Match]| {
            let current_match = &matches[match_index];
            println!("Matched at index {}: {:?}", match_index, current_match);
            
        });
        phrase_matcher.add_with_callback("phrases", &phrase_patterns, add_span_callback).unwrap();
        // unwrap() is safe because because add_with_callback() will not return an error with attrs::LOWER
            
        // Contractions that need special treatment since the separate words are not as they appear in the dictionary
        let contraction_start =  HashMap::from([
            ("ai", "𐑱"), ("ca", "𐑒𐑭"), ("do", "𐑛𐑴"), ("does", "𐑛𐑳𐑟"), 
            ("did", "𐑛𐑦𐑛"), ("sha", "𐑖𐑭"), ("wo", "𐑢𐑴"), ("y'", "𐑘")
        ]);

        let contraction_end = HashMap::from([
            ("n't", "𐑯𐑑"), ("all", "𐑷𐑤"), ("'ve", "𐑝"), ("'ll", "𐑤"), ("'m", "𐑥"), ("'d", "𐑛"),
                                    ("'re", "𐑼")
        ]);

        // Common prefixes and suffixes used in new coinings
        let prefixes=  HashMap::from([
            ("anti", "𐑨𐑯𐑑𐑦"),
            ("counter", "𐑒𐑬𐑯𐑑𐑼"),
            ("de", "𐑛𐑰"),
            ("dis", "𐑛𐑦𐑕"),
            ("esque", "𐑧𐑕𐑒"),
            ("hyper", "𐑣𐑲𐑐𐑼"),
            ("hypo", "𐑣𐑲𐑐𐑴"),
            ("mega", "𐑥𐑧𐑜𐑩"),
            ("meta", "𐑥𐑧𐑑𐑩"),
            ("micro", "𐑥𐑲𐑒𐑮𐑴"),
            ("multi", "𐑥𐑳𐑤𐑑𐑦"),
            ("mis", "𐑥𐑦𐑕"),
            ("neuro", "𐑯𐑘𐑫𐑼𐑴"),
            ("non", "𐑯𐑪𐑯"),
            ("o'er", "𐑴𐑼"),
            ("out", "𐑬𐑑"),
            ("over", "𐑴𐑝𐑼"),
            ("poly", "𐑐𐑪𐑤𐑦"),
            ("post", "𐑐𐑴𐑕𐑑"),
            ("pre", "𐑐𐑮𐑰"),
            ("pro", "𐑐𐑮𐑴"),
            ("pseudo", "𐑕𐑿𐑛𐑴"),
            ("re", "𐑮𐑰"),
            ("sub", "𐑕𐑳𐑚"),
            ("super", "𐑕𐑵𐑐𐑼"),
            ("ultra", "𐑳𐑤𐑑𐑮𐑩"),
            ("un", "𐑳𐑯"),
            ("under", "𐑳𐑯𐑛𐑼")
        ]);
                              
    let suffixes=  HashMap::from([
        ("able", "𐑩𐑚𐑩𐑤"),
        ("bound", "𐑚𐑬𐑯𐑛"),
        ("ful", "𐑓𐑩𐑤"),
        ("hood", "𐑣𐑫𐑛"),
        ("ish", "𐑦𐑖"),
        ("ism", "𐑦𐑟𐑩𐑥"),
        ("less", "𐑤𐑩𐑕"),
        ("like", "𐑤𐑲𐑒"),
        ("ness", "𐑯𐑩𐑕"),
    ]);
    // affixes = prefixes | suffixes
    let affixes: HashMap<_, _> = prefixes
        .iter()
        .chain(suffixes.iter())
        .map(|(k, v)| (k.clone(), v.clone())) // Or .map(|(&k, &v)| (k, v)) for Copy types
        .collect();


    // Words that sometimes change spelling before 'to'
    let have_to =  HashMap::from([
        ("have", "𐑣𐑨𐑓"),
        ("has", "𐑣𐑨𐑕")
    ]);
    let vbd_to =  HashMap::from([
        ("used", "𐑿𐑕𐑑"),
        ("unused", "𐑳𐑯𐑿𐑕𐑑"),
        ("supposed", "𐑕𐑩𐑐𐑴𐑕𐑑")
    ]);
    //before_to = have_to | vbd_to
    let before_to = have_to
        .iter()
        .chain(vbd_to.iter())
        .map(|(k, v)| (k.clone(), v.clone())) // Or .map(|(&k, &v)| (k, v)) for Copy types
        .collect();
    // Suffixes that follow numerals in ordinal numbers

    let ordinal_suffixes =  HashMap::from([
        ("st", "𐑕𐑑"),
        ("nd", "𐑯𐑛"),
        ("rd", "𐑮𐑛"),
        ("th", "𐑔"),
        ("s", "𐑟")
    ]);

    
    let namer_dot_ents: HashSet<&str> = ["PERSON", "FAC", "ORG", "GPE", "LOC", "PRODUCT", "EVENT", "WORK_OF_ART", "LAW"].iter().cloned().collect();


    // Customise the spaCy tokeniser to ensure that initial and final dashes and dashes between words aren't stuck to one
    // of the surrounding words

    // 1. Extract the existing patterns and rules from nlp.tokenizer
    let [prefix, suffix, infix, token_match, url_match] = nlp.tokenizer.patterns();

    // 2. Append `-` as an alternative to the existing infix regex
    let updated_prefix = match prefix {
        Some(existing) if !existing.is_empty() => Some(format!("{}|{existing}", r#"^[-–—]+"#)),
        _ => Some("-|–|—".to_string()),
    };

    let updated_suffix = match suffix {
        Some(existing) if !existing.is_empty() => Some(format!("{}|{existing}", r#"[-–—]+$"#)),
        _ => Some("-|–|—".to_string()),
    };

    let updated_infix = match infix {
        //Some(existing) if !existing.is_empty() => Some(format!("-|—|{existing}")),
        Some(existing) if !existing.is_empty() => Some(format!("{}|{existing}", r#"[.,?!:;\-–—"~\(\)\[\]﻿—]+"#)),
        _ => Some("-|–|—".to_string()),
    };
    //println!("updated_suffix {:#?}", updated_suffix);
    //\u{feff}

    // 3. Build a new TokenizerConfig preserving all other rules & patterns
    let cfg = TokenizerConfig {
        prefix: updated_prefix, //prefix.map(str::to_owned),
        suffix: updated_suffix, //suffix.map(str::to_owned),
        infix: updated_infix,
        token_match: token_match.map(str::to_owned),
        url_match: url_match.map(str::to_owned),
        rules: nlp.tokenizer.rules().clone(),
        faster_heuristics: true,
    };

    // 4. Replace nlp.tokenizer using the shared Vocab
    nlp.tokenizer = Tokenizer::new(Arc::clone(nlp.tokenizer.vocab()), cfg)?;

    //  // Verify
    // let doc = nlp.call("This- -is -a- well?known, state–of—the—art system  inference﻿—that .")?;
    // let tokens: Vec<&str> = doc.iter().map(|t| t.text()).collect();

    // eprint!("{:#?}", tokens);
 
        Ok(Self {
            nlp: nlp,
            phrase_matcher: phrase_matcher,
            dict: words,
            constructed_words: HashMap::<&'a str, &'a str>::new(),
            unknown_words: HashSet::<&'a str>::new(),
            namer_dot_ents: namer_dot_ents,
            s_follows: s_follows,
            uhz_follows: uhz_follows,
            consonants: consonants,
            contraction_start: contraction_start,
            contraction_end: contraction_end,
            prefixes: prefixes,
            suffixes: suffixes,
            affixes: affixes,
            ordinal_suffixes: ordinal_suffixes,
            have_to: have_to,
            vbd_to: vbd_to,
            before_to: before_to,
        })

    }
/*
    /// Render entities as an HTML fragment.
    pub fn render_ents(doc: &spacy::Doc) -> String {
        let text = doc.text();
        let mut out = String::new();
        let mut last = 0usize;
        for e in doc.ents() {
            let a = doc.tokens[e.start()].byte_idx;
            let t = &doc.tokens[e.end() - 1];
            let b = t.byte_idx + t.byte_len;
            let label = e.label_();
            out.push_str(&format!(
                "<mark class=\"entity\" style=\"background: {}; padding: 0.45em 0.6em; margin: 0 0.25em; line-height: 1; border-radius: 0.35em;\">{}<span style=\"font-size: 0.8em; font-weight: bold; line-height: 1; border-radius: 0.35em; vertical-align: middle; margin-left: 0.5rem\">{}</span></mark>",
                default_color(label),
                esc(&text[a..b]),
                esc(label)
            ));
            last = b;
        }
        out.push_str(&esc(&text[last..]).replace('\n', "\n<br>"));
        out.push_str("</div>");
        out
    }
    */

    // Tokenise and tag the text using spaCy as doc
    fn tokenise(&self, text: &str) -> spacy::Doc {

        let doc = self.nlp.make_doc(text);

        let ents = doc.ents();

        // Expand person entities to include titles and take initial 'the' out of entity names
        let titles: HashSet<&str> = [
            "archbishop", "archdeacon",
            "baron", "baroness", "bishop",
            "captain", "count", "countess", "cpt",
            "dame", "deacon", "doctor", "dr.", "dr", "duchess", "duke",
            "earl", "emperor", "empress",
            "gov.", "gov", "governor",
            "justice",
            "king",
            "lady", "lord",
            "marchioness", "marquess", "marquis", "miss", "missus", "mister", "mistress",
            "mr.", "mr", "mrs.", "mrs", "ms.", "ms", "mx.", "mx",
            "pope", "pres.", "pres", "president", "prince", "princess", "prof.", "prof", "professor",
            "queen",
            "rev.", "rev", "reverend",
            "saint", "sen.", "sen", "senator", "sir", "st.", "st",
            "viscount", "viscountess"
        ].iter().cloned().collect();
                    
        let mut last = 0usize;
        let new_ents = Vec::<spacy::Span>::new();
        for mut ent in doc.ents() {
            let a = doc.tokens[ent.start()].byte_idx;
            let t = &doc.tokens[ent.end() - 1];
            let b = t.byte_idx + t.byte_len; 
            last = b;
            let label = ent.label_();
            // Only check for title if it's a person and not the first token
            if label == "PERSON".to_string() && ent.start() != 0 {
                let prev_token = doc.tokens[ent.start() - 1].clone();

                let txt = &doc.text()[t.byte_idx .. t.byte_idx + t.byte_len];
                println!("PERSON: \"{}\"", txt);

                /*
                if prev_token.lower_ in titles:
                    new_ent = Span(doc, ent.start - 1, ent.end, label=ent.label)
                    new_ents.append(new_ent)
                else:
                    new_ents.append(ent)
                */
                //new_ents.append(ent);              
            }
/* 
            elif ent.label_ in self.namer_dot_ents:
                if doc[ent.start].lower_ == "the":
                    new_ent = Span(doc, ent.start + 1, ent.end, label=ent.label)
                    new_ents.append(new_ent)
                else:
                    new_ents.append(ent)
            else:
                new_ents.append(ent)

 */            
            else {
                //new_ents.append(ent);                              
            }
        }
        // filtered_ents = filter_spans(new_ents)
        //    doc.ents = tuple(filtered_ents)



        doc
    }

    fn convert_contraction_start(&self, 
        doc: &spacy::Doc,
        t: &spacy::doc::Token<'_>)
    -> Option<String> {
        if t.i() < doc.len() - 1 {
            if let Some(start) = self.contraction_start.get(t.lower_()) {
                let c = doc.tokens[t.i() + 1].clone();
                let nxt = &doc.text()[c.byte_idx .. c.byte_idx + c.byte_len];
                if let Some(_) = self.contraction_end.get(nxt) {  
                    return Some(start.to_string());
                }
            }
        }
        None
    }

    fn convert_contraction_end(&self, 
        doc: &spacy::Doc,
        t: &spacy::doc::Token<'_>,
        last : Option<char>)
    -> Option<String> {
        if let Some(end) = self.contraction_end.get(t.lower_()) {
            let mut prefix = "";
            if let Some(c) = last {
                if self.consonants.contains(&c) {
                    if *end != "𐑼" {
                        prefix = "𐑩";
                    }
                }
            }
            return Some(prefix.to_string() + *end + t.whitespace());
        }
        None
    }

    fn convert_posessives(&self, 
        t: &spacy::doc::Token<'_>,
        last : Option<char>)
    -> Option<String> {
        if t.lower_() == "'s"  {
            if let Some(c) = last {
                let mut suffix = "𐑟";
                if self.s_follows.contains(&c) {
                    suffix = "S";
                }
                else if self.uhz_follows.contains(&c) {
                    suffix = "𐑩𐑟";
                }
                return Some(suffix.to_string() + t.whitespace());
            }
        }
        None
    }

    // Convert verbs that change pronunciation before 'to',
    // e.g. 'have to', 'used to', 'supposed to'
    fn convert_verbs_before_to(&self, 
        doc: &spacy::Doc,
        t: &spacy::doc::Token<'_>)
    -> Option<String> {
        /*
        # Convert verbs that change pronunciation before 'to', e.g. 'have to', 'used to', 'supposed to'
        elif token.lower_ in self.before_to and token.i < len(doc) - 1 and doc[token.i + 1].lower_ == "to":
            # 'have' only changes pronunciation where 'have to' means 'must'
            if token.lower_ in self.have_to and doc[token.i + 2].tag_ in ["VB", "VBP"]:
                text_split_shaw += self.have_to[token.lower_] + token.whitespace_
            # 'used', 'supposed' etc. only change pronunciation in the past tense, not past participle
            elif token.lower_ in self.vbd_to and token.tag_ in ["VBD", "VBN", "."]:
                text_split_shaw += self.vbd_to[token.lower_] + token.whitespace_

         */

        if t.i() < doc.len() - 1 {
            if let Some(before) = self.before_to.get(t.lower_()) {
                let c = doc.tokens[t.i() + 1].clone();
                let nxt = &doc.text()[c.byte_idx .. c.byte_idx + c.byte_len];
                if nxt == "to" {
                    // 'have' only changes pronunciation where 'have to' means 'must'
                    if let Some(have_or_has) = self.have_to.get(t.lower_()) {  
                        if t.i() < doc.len() - 2 {
                            let oc = doc.tokens[t.i() + 2].clone();
                            let obj = &doc.text()[oc.byte_idx .. oc.byte_idx + oc.byte_len];
                            let tag = doc.vocab().strings.get_or_empty(oc.tag);
                            //if token.lower_ in self.have_to and doc[token.i + 2].tag_ in ["VB", "VBP"]:
                            if tag == "VB" || tag == "VBP" {
                                return Some(have_or_has.to_string() + t.whitespace());
                            }
                        }
                    }
                    // 'used', 'supposed' etc. only change pronunciation in the past tense, not past participle
                    else if let Some(vbd) = self.vbd_to.get(t.lower_()){
                        if t.tag_() == "VBD" ||  t.tag_() =="VBN" || t.tag_() == "." {
                            return Some(vbd.to_string() + t.whitespace())
                        } 
                    }
                }
            }
        }
        None
    }

    fn convert_ordinal_suffixes(&self, t: &spacy::doc::Token<'_>)
    -> Option<String> {

        if let Some(caps) = ORDINAL_RE.captures(&t.lower_()) {
            let number_part = &caps[1];
            let suffix_part = &caps[2];
            let suffix = self.ordinal_suffixes.get(suffix_part).unwrap();
            return Some(number_part.to_string() + suffix + t.whitespace());
        }
        None  
    }

    fn convert_dictionionary_match(&self, t: &spacy::doc::Token<'_>)
    -> Option<String> {
        if let Some(word_vec) = self.dict.get(t.lower_())  {

            // Loop through the words in the ReadLex and look for matches, and only apply the namer dot to the first word
            // in a name (or not at all for initialisms marked with ⸰)
            for w in word_vec {
                // FIXME the three if conditions can be combined!
                if w.tag == t.tag_() {
                    // Match the part of speech for heteronyms
                    let mut prefix = "";

                    if t.ent_iob_() == "B" 
                        && self.namer_dot_ents.contains(t.ent_iob_())
                        && !(w.shaw.starts_with('⸰'))
                    {
                        prefix = "·";
                    }
                    let s: String = prefix.to_string() + &w.shaw + t.whitespace();
                    return Some(s);
                }
                else if ((w.tag == "NN" || w.tag == "0") && t.tag_() == "NNP") 
                    || ((w.tag == "NNS" || w.tag == "0") && t.tag_() == "NNPS")
                {
                    // For any proper nouns not in the ReadLex, match if an identical common noun exists
                    let mut prefix = "";
                    
                    if t.ent_iob_() == "B" 
                        && self.namer_dot_ents.contains(t.ent_iob_())
                        && !(w.shaw.starts_with('⸰'))
                    {
                        prefix = "·";
                    }
                    let s: String = prefix.to_string() + &w.shaw + t.whitespace();
                    return Some(s);
                }
                else if w.tag == "0" {
                    // Match words with only one pronunciation
                    let mut prefix = "";

                    if t.ent_iob_() == "B" 
                        && self.namer_dot_ents.contains(t.ent_iob_())
                        && !(w.shaw.starts_with('⸰'))
                    {
                        prefix = "·";
                    }
                    
                    let s: String = prefix.to_string() + &w.shaw + t.whitespace();
                    return Some(s);
                }                
            }
        }
        None
    }


    fn convert_constructed_plural(&self, t: &spacy::doc::Token<'_>)
    -> Option<String> {
        let constructed_warning: String = "⚠️".to_string();

        if t.lower_().ends_with("s") {
            // target_word is token without final 's'
            let target_word: String = match t.lower_().char_indices().next_back() {
                Some((idx, _)) => t.lower_()[..idx].to_string(),
                None => String::new(), // Handles empty strings - can't happen
            };
            if let Some(word_vec) = self.dict.get(&target_word) {
                for w in word_vec {
                    let mut prefix = "";
                    let mut suffix = "";

                    let last_shaw = w.shaw.chars().last().unwrap();

                    if self.s_follows.contains(&last_shaw) {
                        suffix = "𐑕";
                    }
                    else if self.uhz_follows.contains(&last_shaw) {
                        suffix = "𐑩𐑟";
                    }
                    else {
                        suffix = "𐑟";                    
                    }
                    if t.ent_iob_() == "B" && self.namer_dot_ents.contains(t.ent_type_())
                    && w.shaw.starts_with("⸰") {
                        prefix = "·";
                    }
                    // FIXME - why do we just accept the first possibility?
                    // FIXME - update list of constructed words
                    let s: String = prefix.to_string() + &w.shaw + suffix + &constructed_warning + t.whitespace();
                    return Some(s);
                }
            }
        }
        None 
    }

    fn convert_constructed_affixes(&self, t: &spacy::doc::Token<'_>)
    -> Option<String> {
        let constructed_warning: String = "⚠️".to_string();

        // Try to construct a match using common prefixes and suffixes
        // and include a warning symbol to aid proof reading
        for j in self.affixes.keys() {
            let mut prefix = "";
            let mut suffix = "";
            let mut target_word= String::new();
            if t.lower_().starts_with(*j) 
            && self.prefixes.contains_key(*j)
            {
                prefix = self.prefixes.get(j).unwrap();
                suffix = "";
                let len_j = j.chars().count();
                // The target word is the token with the latin prefix removed 
                let idx = t.lower_().char_indices().skip(len_j).next().unwrap().0;
                target_word = t.lower_()[idx..].to_string();
            }
            else if t.lower_().ends_with(*j) 
            && self.suffixes.contains_key(*j)
            {
                prefix = "";
                suffix = self.prefixes.get(j).unwrap();
                let len_j = j.chars().count();
                // The target word is the token with the latin prefix removed 
                let idx = t.lower_().char_indices().skip(len_j).next().unwrap().0;
                target_word = t.lower_()[..idx].to_string();
            }
            else {
                continue;
            }
            if let Some(word_vec) = self.dict.get(&target_word) {

                for w in word_vec {
                    if t.ent_iob_() == "B"
                    && self.namer_dot_ents.contains(t.ent_type_())
                    && !w.shaw.starts_with('⸰') {
                        prefix  = "·";
                    }
                    //let val: String = (prefix.to_string() + &w.shaw + suffix).clone();
                    //let key = t.lower_();
                    //self.constructed_words.insert(key, &val);
                    let s: String = prefix.to_string() + &w.shaw + suffix + &constructed_warning + t.whitespace();
                    return Some(s);
                }
            }
        }
        None  
    }

    fn convert(&self, doc: spacy::Doc) -> String {

        let mut result = String::new();

        for t in doc.iter() {
            if let Some(r) = self.convert_contraction_start(&doc, &t) {
                result.push_str(&r);
            }
            else if let Some(r) = self.convert_contraction_end(&doc, &t, result.chars().last()) {
                result.push_str(&r);
            }
            else if let Some(r) = self.convert_posessives(&t, result.chars().last()) {
                result.push_str(&r);
            }
            else if let Some(r) = self.convert_verbs_before_to(&doc, &t) {
                result.push_str(&r);
            }
            else if let Some(r) = self.convert_ordinal_suffixes(&t) {
                result.push_str(&r);
            }
            else if let Some(r) = self.convert_dictionionary_match(&t) {
                result.push_str(&r);              
            }
            else if let Some(r) = self.convert_constructed_plural(&t) {
                result.push_str(&r);              
            }
            else if let Some(r) = self.convert_constructed_affixes(&t) {
                result.push_str(&r);              
            }
            else {
                // No match, do not convert the word
                if t.text().chars().all(char::is_alphabetic) {
                    let r = t.text().to_string()+ "⛔" + t.whitespace();
                    result.push_str(&r);
                    // FIXME update unknown words list
                }
                else {
                    let r = t.text().to_string() + t.whitespace();
                    result.push_str(&r)
                }

            }
        }
        
        result
        
    }

            
    pub fn transliterate(&self, text : String)  -> String {
        //println!("{}", text);
        let doc = self.tokenise(&text);
        let result = self.convert(doc);
        smartypants(&result)
    }
}