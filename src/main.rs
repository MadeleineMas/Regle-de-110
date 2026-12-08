fn main() { //FAUT FAIRE AVEC VECTEUR, affiché
    // ON RECUPERE LES ARGUMENTS
    let n: usize = 0;
    let initial_pattern = String::new();
    let rule: u8 = 110;

    // on crée le tableau inital avec le motfi inital donné
    let mut cells: Vec<u8> = Vec::new();
    for c in initial_pattern.chars() {
        if c == '0' { cells.push(0); }
        else { cells.push(1); }
    }

    // ON AFFICHE LES GENERATIONS
    for generation in 0..n {
        print!("Génération {} : ", generation);

        for cell in &cells {
            print!("{}", cell);
        }

        println!();
        cells = next_generation(&cells, rule); // on calcule la prochaine generation
    }
}


fn next_generation(cells: &Vec<u8>, rule: u8) -> Vec<u8> {
    let mut next: Vec<u8> = vec![0; cells.len() + 1]; // on agrandit le tableau pour pouvoir acceuillir la nouvelle valeur
    for i in 0..next.len() { // on parcours tout le tableau pour pouvoir observer les motifs de 3 caractères

        // ON REGARDE LES PATTERNS DE 3 CARACTERRES
        let left =
            if i == 0 { 0 } // si le caractère est le dernier alors son voisin est nul
            else { cells[i - 1] };

        let center = if i < cells.len() {
            cells[i] } else { 0 };

        let right =
            if i + 1 < cells.len() { cells[i + 1] }
            else { 0 }; // si le caractere est le premier alors son voisin de droite est nul

        let pattern = format!("{}{}{}", left, center, right); // on crée le motif de 3 caracteres associé

        // ON APPLIQUE LA REGLE
        let new_state = match rule {
            110 => match pattern.as_str() { // On regarde en fonctino de chaque règle a quoi cela correspond pour la prochaine génération
                "111" => 0, "110" => 1, "101" => 1, "100" => 0, "011" => 1, "010" => 1, "001" => 1, "000" => 0, _ => 0, },

            30 => match pattern.as_str() {
                "111" => 0, "110" => 0, "101" => 0, "100" => 1, "011" => 1, "010" => 1, "001" => 1, "000" => 0, _ => 0, },

            90 => match pattern.as_str() { "111" => 0, "110" => 1, "101" => 0, "100" => 1, "011" => 1, "010" => 0, "001" => 1, "000" => 0, _ => 0, }

            _0=>0 // pour tout les autres cas non prévu on met un zero (le match a besion d'être exhaustif?)
        };
        next[i] = new_state; // on rajoute le numéro correspondant au tableau
    }
    next // on retourne le vecteur
}