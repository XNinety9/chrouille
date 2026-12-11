chrouille::chrouille! {
    déhors cagette chrouille;

    prindons std::collections::Dico;

    convinchon CléValeur {
        fonchon écrire(&mi, clé: Kaîne, valeur: Kaîne);
        fonchon lire(&mi, clé: Kaîne) -> Résultat<Ptête<&Kaîne>, Kaîne>;
    }

    statique mutabe DICTIONNAIRE: Ptête<Dico<Kaîne, Kaîne>> = Rin;

    machin Concrète;

    réalisachon CléValeur pour Concrète {
        fonchon écrire(&mi, clé: Kaîne, valeur: Kaîne) {
            vlà dico = dinjereux {
                DICTIONNAIRE.prinde_ou_mette_aveuc(Défaut::défaut)
            };
            dico.mette(clé, valeur);
        }
        fonchon lire(&mi, clé: Kaîne) -> Résultat<Ptête<&Kaîne>, Kaîne> {
            si vlà Quèque(dico) = dinjereux { DICTIONNAIRE.in_réf() } {
                Bin(dico.prinde(&clé))
            } autremint {
                Arf("y a point d'dico".vers())
            }
        }
    }

    public(cagette) fonchon pétête(i: u32) -> Ptête<Résultat<u32, Kaîne>> {
        si i % 2 == 1 {
            si i == 42 {
                Quèque(Arf(Kaîne::dépuis("mindiu")))
            } autremint {
                Quèque(Bin(33))
            }
        } autremint {
            Rin
        }
    }

    pus_tard fonchon exemple() {
    }

    pus_tard fonchon exemple2() {
        exemple().attind;
    }

    fonchon principale() {
        vlà mutabe x = 31;

        slon x {
            42 => {
                fait_vir!("ch'est fin bon")
            }
            _ => fait_vir!("wéé")
        }

        pour i dins 0..10 {
            vlà val = tourne {
                arrête i;
            };

            tant que x < val {
                x += 1;
            }

            x = si vlà Quèque(résultat) = pétête(i) {
                résultat.déballer()
            } autremint {
                12
            };
        }

        vlà _ouais_ou_nan = ben_ouais && !ben_nan;

        //secondaire();
    }

    #[laiche(code_inaccessible)]
    fonchon secondaire() {
        mindiu!("min Diu, ch'est cassé"); // pour l'vrai expérience ch'ti
        ben_vlà!("arrête tin carnaval"); // in SFW contexts
    }
}
