//! The Stone UI: a login page read as a form for the PC interface (`station_form`
//! draws it): what can be filled in and pressed, in order, with their names. The page
//! itself, its texts and its actions stay the game's and the server's.

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Field { password: bool },
    Toggle,
    Button,
}

/// One thing on the form: the page's object, and what it is called.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub obj: usize,
    pub kind: Kind,
    pub label: String,
    /// its label turned red: it was sent without
    pub missing: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    pub title: String,
    /// what the page says of itself
    pub help: String,
    pub items: Vec<Item>,
    pub notes: Vec<String>,
}

impl Form {
    /// The button Enter presses: the first.
    pub fn first(&self) -> Option<&Item> {
        self.items.iter().find(|i| i.kind == Kind::Button)
    }

    pub fn at(&self, obj: usize) -> Option<usize> {
        self.items.iter().position(|i| i.obj == obj)
    }
}

impl Page {
    /// The page as a form; none where it has something a form has no place for (a list
    /// to choose from), or nothing to press.
    pub fn form(&self) -> Option<Form> {
        let mut grid: Vec<usize> = Vec::new();
        for r in 0..self.grid.rows {
            for c in 0..self.grid.cols {
                if let Some(i) = self.grid.cell(c, r)
                    && !grid.contains(&i)
                {
                    grid.push(i);
                }
            }
        }
        let words = |o: &Obj| o.text.as_deref().unwrap_or("").trim().to_string();
        // the word on `o`'s line, to its left
        let beside = |i: usize| {
            let o = &self.objs[i];
            (0..self.objs.len()).filter(|k| !grid.contains(k)).filter(|&k| {
                let l = &self.objs[k];
                l.class == Class::Text && !l.wrap && !words(l).is_empty() && l.x < o.x && (l.y - o.y).abs() <= 8
            }).max_by_key(|&k| self.objs[k].x)
        };
        let mut form = Form::default();
        let mut named = Vec::new();
        for &i in &grid {
            let o = &self.objs[i];
            let kind = match o.class {
                Class::Text => Kind::Field { password: o.password },
                Class::Toggle => Kind::Toggle,
                Class::Button => Kind::Button,
                Class::Combo | Class::Object => return None,
            };
            let by = if kind == Kind::Button { None } else { beside(i) };
            named.extend(by);
            let label = match (&kind, by) {
                (Kind::Button, _) => words(o),
                (_, Some(k)) => words(&self.objs[k]),
                (_, None) => o.label.clone().unwrap_or_default(),
            };
            // (`CheckName`'s red, where a label is gold)
            let missing = by.is_some_and(|k| { let c = self.objs[k].text_color; c[0] > 0.85 && c[1] < 0.7 });
            form.items.push(Item { obj: i, kind, label, missing });
        }
        form.first()?;
        for (i, o) in self.objs.iter().enumerate() {
            let s = words(o);
            // (the fields a page keeps out of sight are in its corner; the legend's words
            // are on the bar under the painting)
            let hidden = o.x == 0 && o.y == 0;
            if o.class != Class::Text || grid.contains(&i) || named.contains(&i) || s.is_empty() || hidden || o.y >= 376 || o.text_color == GREY {
                continue;
            }
            if o.wrap && o.x >= 400 {
                // (its greyed fields are not on the form)
                form.help = crate::pregame::station::dialog::stone_ui::plain(&s, &["greyed"]);
            } else if o.center && form.title.is_empty() {
                form.title = if s == "ID Create" { "Create Account".into() } else { s };
            } else {
                form.notes.push(s);
            }
        }
        Some(form)
    }

    /// How far down the logo of its painting comes: the login's own has it over the bar,
    /// the other one large on the sky.
    pub fn logo_foot(&self) -> f32 {
        let large = vi::hash::hash_resource_id(r"P:\studio\eqps2\Game_Assets\UI\2stbk00.tga");
        if self.objs.iter().any(|o| o.image == large) { 233.0 } else { 0.0 }
    }

    /// The page's painting alone.
    pub fn draw_backdrop(&mut self, vui: &Vui, r: &mut dyn Layout) {
        for k in 0..self.order.len() {
            let o = &mut self.objs[self.order[k]];
            if o.class == Class::Object && o.image != 0 && o.texture == 0 {
                o.draw(vui, r);
            }
        }
    }

    /// Whether object `i` asks for the keys' own words of its field (`Page::key_down`'s
    /// first half: the object's own answer to a key, whatever is selected).
    pub fn press(&mut self, i: usize, key: i32, out: &mut Vec<Out>) {
        self.objs[i].key_down(key, out);
    }
}
