//! My Presets: the user's .crankup files in Application Support/CrankUp/Presets, sorted by name.
//! Names are unique (ignoring case); every change is written to disk at once. The same folder and
//! rules as the Swift app (Library.swift) and the Windows app (PresetLibrary in Model.cs).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::model::{Error, Rig};

#[derive(Clone, Debug, PartialEq)]
pub struct UserPreset {
    pub path: PathBuf,
    pub name: String,
    pub description: String,
    pub kinds: Vec<usize>,
    pub scenes: usize,
    pub modified: SystemTime,
}

pub struct Library {
    pub folder: PathBuf,
    pub items: Vec<UserPreset>,
}

/// Natural, case-insensitive order: "Preset 2" before "Preset 10".
pub fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut n = String::new();
                while let Some(c) = x.peek().copied().filter(char::is_ascii_digit) { n.push(c); x.next(); }
                let mut m = String::new();
                while let Some(d) = y.peek().copied().filter(char::is_ascii_digit) { m.push(d); y.next(); }
                let ord = n.trim_start_matches('0').len().cmp(&m.trim_start_matches('0').len())
                    .then_with(|| n.trim_start_matches('0').cmp(m.trim_start_matches('0')));
                if ord != std::cmp::Ordering::Equal { return ord; }
            }
            (Some(c), Some(d)) => {
                if c != d { return c.cmp(&d); }
                x.next();
                y.next();
            }
        }
    }
}

/// Two paths to one file (the temporary folder, for one, is reached through a symbolic link).
pub fn same(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    canon(a) == canon(b)
}

/// Trims the name and keeps it short enough for the header.
pub fn clean(name: &str) -> String { name.trim().chars().take(100).collect() }

impl Library {
    pub fn new(folder: PathBuf) -> Library {
        let mut l = Library { folder, items: Vec::new() };
        l.reload();
        l
    }

    pub fn reload(&mut self) {
        let mut items = Vec::new();
        if let Ok(dir) = std::fs::read_dir(&self.folder) {
            for entry in dir.flatten() {
                let path = entry.path();
                let hidden = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
                if hidden || path.extension().map(|e| e.to_string_lossy().to_lowercase()) != Some("crankup".into()) { continue; }
                let Ok(rig) = Rig::read(&path) else { continue };
                let modified = entry.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
                let scenes = if rig.has_scenes() { rig.used_scenes().len().max(if rig.separate { rig.sounds.len() + 1 } else { 0 }) } else { 0 };
                items.push(UserPreset { path, name: rig.name.clone(), description: rig.description.clone(), kinds: rig.pedals.iter().map(|p| p.kind).collect(), scenes, modified });
            }
        }
        items.sort_by(|a, b| natural(&a.name, &b.name));
        self.items = items;
    }

    pub fn named(&self, name: &str) -> Option<&UserPreset> { self.items.iter().find(|i| i.name.to_lowercase() == name.trim().to_lowercase()) }
    pub fn item(&self, path: Option<&Path>) -> Option<&UserPreset> {
        let path = path?;
        self.items.iter().find(|i| same(&i.path, path))
    }

    /// A file for `name` that no other preset uses. Characters a file name cannot hold become dashes.
    fn file_for(&self, name: &str, keeping: Option<&Path>) -> PathBuf {
        let mut base: String = name.chars().map(|c| if "/:\\".contains(c) || c == '\n' || c == '\r' { '-' } else { c }).collect();
        if base.starts_with('.') { base = format!("-{}", &base[1..]); }
        let url = |stem: &str| self.folder.join(format!("{stem}.crankup"));
        let mut candidate = url(&base);
        let mut n = 2;
        while candidate.exists() && !keeping.is_some_and(|k| same(&candidate, k)) {
            candidate = url(&format!("{base} {n}"));
            n += 1;
        }
        candidate
    }

    /// Saves the rig as `name`. A preset that already has the name is replaced.
    pub fn save(&mut self, rig: &Rig, name: &str) -> Result<PathBuf, Error> {
        let name = clean(name);
        if name.is_empty() { return Err("Give the preset a name.".into()); }
        std::fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let mut copy = rig.clone();
        copy.name = name.clone();
        let path = self.named(&name).map(|i| i.path.clone()).unwrap_or_else(|| self.file_for(&name, None));
        copy.write(&path)?;
        self.reload();
        Ok(path)
    }
    /// Writes the rig over an existing preset and keeps the preset's name.
    pub fn update(&mut self, item: &UserPreset, rig: &Rig) -> Result<(), Error> {
        let mut copy = rig.clone();
        copy.name = item.name.clone();
        copy.write(&item.path)?;
        self.reload();
        Ok(())
    }
    pub fn rename(&mut self, item: &UserPreset, new_name: &str) -> Result<PathBuf, Error> {
        let name = clean(new_name);
        if name.is_empty() { return Err("Give the preset a name.".into()); }
        if let Some(other) = self.named(&name)
            && !same(&other.path, &item.path)
        {
            return Err(format!("A preset named “{name}” already exists."));
        }
        let mut rig = Rig::read(&item.path)?;
        rig.name = name.clone();
        let path = self.file_for(&name, Some(&item.path));
        rig.write(&path)?;
        if !same(&path, &item.path) { let _ = std::fs::remove_file(&item.path); }
        self.reload();
        Ok(path)
    }
    /// Writes a new description into the preset's file; empty text removes it.
    pub fn describe(&mut self, item: &UserPreset, description: &str) -> Result<(), Error> {
        let mut rig = Rig::read(&item.path)?;
        rig.description = description.trim().chars().take(crate::model::DESCRIPTION_LIMIT).collect();
        rig.write(&item.path)?;
        self.reload();
        Ok(())
    }
    pub fn duplicate(&mut self, item: &UserPreset) -> Result<PathBuf, Error> {
        let rig = Rig::read(&item.path)?;
        let name = self.free(&format!("{} copy", item.name));
        self.save(&rig, &name)
    }
    /// Moves the preset to the Trash, so a mistake can be undone in Finder.
    pub fn delete(&mut self, item: &UserPreset) -> Result<(), Error> {
        trash::delete(&item.path).map_err(|e| e.to_string())?;
        self.reload();
        Ok(())
    }
    /// Copies preset files into My Presets. A name that is taken gets a number.
    pub fn add(&mut self, files: &[PathBuf]) -> Result<Vec<PathBuf>, Error> {
        let mut added = Vec::new();
        for file in files {
            let rig = Rig::read(file)?;
            let name = self.free(&rig.name);
            added.push(self.save(&rig, &name)?);
        }
        Ok(added)
    }
    /// `name`, or `name 2`, `name 3` … whichever no preset uses yet.
    pub fn free(&self, name: &str) -> String {
        let base = if clean(name).is_empty() { "My Preset".to_string() } else { clean(name) };
        let mut candidate = base.clone();
        let mut n = 2;
        while self.named(&candidate).is_some() {
            candidate = format!("{base} {n}");
            n += 1;
        }
        candidate
    }
}
