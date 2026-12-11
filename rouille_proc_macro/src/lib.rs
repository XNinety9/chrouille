rouille_compilogenese::rouille! {
    utilisons macro_procédurale::{Groupe, Identifiant, FluxDeJetons, ArbreDeJetons};

    fonction remplacer_identifiant(identifiant: Identifiant) -> PeutÊtre<ArbreDeJetons> {
        soit identifiant_chaîne = identifiant.vers_chaîne();

        soit nouvelle_chaîne = selon identifiant_chaîne.en_tant_que_chaîne() {
            "Arf" => "Err",
            "Bin" => "Ok",
            "Kaîne" => "String",
            "Dico" => "HashMap",
            "Défaut" => "Default",
            "Biêtise" => "Error",
            "Ptête" => "Option",
            "Quèque" => "Some",
            "Rin" => "None",
            "Résultat" => "Result",
            "Mi" => "Self",
            "fait_vir" => "println",
            "arrête" => "break",
            "pus_tard" => "async",
            "attind" => "await",
            "tourne" => "loop",
            "bouge" => "move",
            "cagette" => "crate",
            "code_inaccessible" => "unreachable_code",
            "comme" => "as",
            "constint" => "const",
            "convinchon" => "trait",
            "dinjereux" => "unsafe",
            "dins" => "in",
            "dépuis" => "from",
            "dynamique" => "dyn",
            "déballer" => "unwrap",
            "défaut" => "default",
            "in_réf" => "as_ref",
            "es" => "io",
            "déhors" => "extern",
            "ben_nan" => "false",
            "fonchon" => "fn",
            "finbon" => "super",
            "mette" => "insert",
            "prinde" => "get",
            "laiche" => "allow",
            "mindiu" | "ben_vlà" => "panic",
            "module" => "mod",
            "mutabe" => "mut",
            "nouvieau" => "new",
            "où" => "where",
            "pour" => "for",
            "prinde_ou_mette_aveuc" => "get_or_insert_with",
            "principale" => "main",
            "public" => "pub",
            "que" => Rien?, // avale l'mot pour pouvoir écrire « tant que »
            "rinvoie" => "return",
            "réalisachon" => "impl",
            "réf" => "ref",
            "slon" => "match",
            "si" => "if",
            "autremint" => "else",
            "mi" => "self",
            "vlà" => "let",
            "statique" => "static",
            "machin" => "struct",
            "espère" => "expect",
            "tant" => "while",
            "prindons" => "use",
            "vers" => "into",
            "ben_ouais" => "true",
            "énumérachon" => "enum",
            "Groupe" => "Group",
            "Identifiant" => "Ident",
            "FluxDeJtons" => "TokenStream",
            "ArbreDeJtons" => "TokenTree",
            "vers_chaîne" => "to_string",
            "en_tant_que_chaîne" => "as_str",
            "portée" => "span",
            "Tableau" => "Vec",
            "flux" => "stream",
            "pousse" => "push",
            "étindre" => "extend",
            "délimiteur" => "delimiter",
            "Ponctuation" => "Punct",
            "Litéral" => "Literal",
            "macro_procédurale" => "proc_macro",
            _ => &identifiant_chaîne,
        };

        soit nouvel_identifiant = Identifiant::nouveau(nouvelle_chaîne, identifiant.portée());
        Quelque(ArbreDeJetons::Identifiant(nouvel_identifiant))
    }

    fonction remplacer_arbre(jeton: ArbreDeJetons, sortie: &mutable Tableau<ArbreDeJetons>) {
        selon jeton {
            ArbreDeJetons::Groupe(groupe) => {
                soit mutable groupe_elements = Tableau::nouveau();
                remplacer_le_flux(groupe.flux(), &mutable groupe_elements);
                soit mutable nouveau_flux = FluxDeJetons::nouveau();
                nouveau_flux.étendre(groupe_elements);
                sortie.pousser(ArbreDeJetons::Groupe(Groupe::nouveau(groupe.délimiteur(), nouveau_flux)));
            }
            ArbreDeJetons::Identifiant(identifiant) => {
                si soit Quelque(identifiant) = remplacer_identifiant(identifiant) {
                    sortie.pousser(identifiant);
                }
            }
            ArbreDeJetons::Ponctuation(..) | ArbreDeJetons::Litéral(..) => {
                sortie.pousser(jeton);
            }
        }
    }

    fonction remplacer_le_flux(arbre_de_jetons: FluxDeJetons, sortie: &mutable Tableau<ArbreDeJetons>) {
        pour jeton de arbre_de_jetons {
            remplacer_arbre(jeton, sortie)
        }
    }

    #[macro_procédurale]
    public fonction chrouille(élément: FluxDeJetons) -> FluxDeJetons {
        soit mutable retourné = Tableau::nouveau();
        remplacer_le_flux(élément, &mutable retourné);
        soit mutable sortie = FluxDeJetons::nouveau();
        sortie.étendre(retourné);
        sortie
    }
}
