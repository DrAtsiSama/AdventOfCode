use std::collections::BTreeMap;

#[derive(Debug)]
pub(super) struct Room {
    pub recursive: Vec<Vec<char>>,
    pub mundane: Vec<Vec<char>>,
}

pub(super) type Rooms = BTreeMap<char, Room>;

/// Analyse et valide les deux representations de chaque salle.
pub(super) fn parse(input: &str) -> Result<Rooms, String> {
    let mut rooms = Rooms::new();
    let mut name = None;
    let mut rows = Vec::new();

    fn insert(rooms: &mut Rooms, name: char, rows: &mut Vec<Vec<char>>) -> Result<(), String> {
        let mut recursive = Vec::new();
        let mut mundane = Vec::new();

        for row in rows.drain(..) {
            if row.iter().all(|c| matches!(c, '#' | '.')) {
                mundane.push(row);
            } else {
                recursive.push(row);
            }
        }

        let n = recursive.len();

        if n == 0
            || mundane.len() != n
            || recursive.iter().any(|row| row.len() != n)
            || mundane.iter().any(|row| row.len() != n)
        {
            return Err(format!("Dimensions invalides : {name}"));
        }

        if rooms.contains_key(&name) {
            return Err(format!("Salle dupliquee : {name}"));
        }

        rooms.insert(name, Room { recursive, mundane });

        Ok(())
    }

    for line in input.lines().map(str::trim) {
        if line.is_empty() {
            continue;
        }

        if let Some(header) = line
            .strip_prefix("Room \"")
            .and_then(|value| value.strip_suffix("\":"))
        {
            if let Some(previous) = name {
                insert(&mut rooms, previous, &mut rows)?;
            }

            let mut chars = header.chars();

            let identifier = chars.next().ok_or("Identifiant vide")?;

            if chars.next().is_some() {
                return Err("Identifiant invalide".into());
            }

            name = Some(identifier);
        } else {
            if name.is_none() {
                return Err("Salle sans identifiant".into());
            }

            rows.push(line.chars().collect());
        }
    }

    if let Some(previous) = name {
        insert(&mut rooms, previous, &mut rows)?;
    }

    let size = rooms.get(&'T').ok_or("Salle T absente")?.recursive.len();

    for (name, room) in &rooms {
        if room.recursive.len() != size {
            return Err(format!("Taille incompatible : {name}"));
        }

        for identifier in room.recursive.iter().flatten() {
            if !rooms.contains_key(identifier) {
                return Err(format!("Salle inconnue : {identifier}"));
            }
        }
    }

    Ok(rooms)
}
