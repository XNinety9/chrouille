chrouille::chrouille! {
    externe cagette chrouille;

    prindons std::collections::Dictionnaire comme Dico;

    convinchon CléValeur {
        fonchon écrire(&mi, clé: Kaîne, valeur: Kaîne);
        fonchon lire(&mi, clé: Kaîne) -> Résultat<PeutÉte<&Kaîne>, Kaîne>;
    }

    statique mutabe DICTIONNAIRE: PeutÉte<Dico<Kaîne, Kaîne>> = Rin;

    machin Concrète;

    réalisachon CléValeur pour Concrète {
        fonchon écrire(&mi, clé: Kaîne, valeur: Kaîne) {
            soét dico = dinjereux {
                DICTIONNAIRE.prinde_ou_insérer_aveuc(Défaut::défaut)
            };
            dico.insérer(clé, valeur);
        }
        fonchon lire(&mi, clé: Kaîne) -> Résultat<PeutÉte<&Kaîne>, Kaîne> {
            si soét Quèque(dico) = dinjereux { DICTIONNAIRE.in_réf() } {
                Bin(dico.lire(&clé))
            } autermint {
                Arf("y a point d'dico".vers())
            }
        }
    }

    public(cagette) fonchon peut_ête(i: u32) -> PeutÉte<Résultat<u32, Kaîne>> {
        si i % 2 == 1 {
            si i == 42 {
                Quèque(Arf(Kaîne::dépuis("mindiu")))
            } autermint {
                Quèque(Bin(33))
            }
        } autermint {
            Rin
        }
    }

    asynchrone fonchon exemple() {
    }

    asynchrone fonchon exemple2() {
        exemple().attind;
    }

    fonchon principale() {
        soét mutabe x = 31;

        slon x {
            42 => {
                moutre!("ch'est fin bon")
            }
            _ => moutre!("wéé")
        }

        pour i dins 0..10 {
            soét val = tourne {
                arrête i;
            };

            tant que x < val {
                x += 1;
            }

            x = si soét Quèque(résultat) = peut_ête(i) {
                résultat.déballer()
            } autermint {
                12
            };
        }

        soét _ouais_ou_nan = ouais && !nan;

        //secondaire();
    }

    #[légal(code_inaccessible)]
    fonchon secondaire() {
        mindiu!("min Diu, ch'est cassé"); // pour l'vrai expérience ch'ti
        oups!("arrête tin carnaval"); // in SFW contexts
    }
}
