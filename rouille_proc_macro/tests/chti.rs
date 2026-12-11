// Test d'intégration : on écrit du vrai code en ch'ti et on vérifie qu'il
// compile et qu'il fait ce qu'on attend.

chrouille::chrouille! {
    prindons std::collections::Dico;
    prindons std::fmt;

    constint BIÈRES_PAR_CASIER: u32 = 24;
    statique VILLE: &str = "Bergues";

    #[derive(Debug, PartialEq, Clone, Copy)]
    énumérachon Frite {
        Maigre,
        Grasse,
        Fricadelle(u32),
    }

    machin Baraque {
        nom: Kaîne,
        cornets: Tableau<Frite>,
    }

    convinchon Vind {
        fonchon prix(&mi) -> u32;
        fonchon nom(&mi) -> Kaîne {
            Kaîne::dépuis("inconnu")
        }
    }

    réalisachon Vind pour Frite {
        fonchon prix(&mi) -> u32 {
            slon mi {
                Frite::Maigre => 3,
                Frite::Grasse => 4,
                Frite::Fricadelle(n) => 2 * n,
            }
        }
    }

    réalisachon Baraque {
        public fonchon nouvieau(nom: &str) -> Mi {
            Mi { nom: nom.vers(), cornets: Tableau::nouvieau() }
        }

        public fonchon vinde(&mutabe mi, f: Frite) {
            mi.cornets.pousse(f);
        }

        public fonchon recette(&mi) -> u32 {
            vlà mutabe total = 0;
            pour f dins mi.cornets.iter() {
                total += f.prix();
            }
            total
        }
    }

    réalisachon fmt::Display pour Baraque {
        fonchon fmt(&mi, f: &mutabe fmt::Formatter) -> fmt::Result {
            write!(f, "{} ({} cornets)", mi.nom, mi.cornets.len())
        }
    }

    fonchon total_générique<T>(choses: &[T]) -> u32 où T: Vind {
        choses.iter().map(|c| c.prix()).sum()
    }

    fonchon dynamique_prix(chose: &dynamique Vind) -> u32 {
        chose.prix()
    }

    fonchon divise(a: u32, b: u32) -> Résultat<u32, Kaîne> {
        si b == 0 {
            rinvoie Arf(Kaîne::dépuis("on n'divise point par zéro, biloute"));
        }
        Bin(a / b)
    }

    fonchon premier_pair(v: &[u32]) -> Ptête<u32> {
        pour &x dins v {
            si x % 2 == 0 {
                rinvoie Quèque(x);
            }
        }
        Rin
    }

    module estaminet {
        public fonchon tournée() -> u32 {
            finbon::BIÈRES_PAR_CASIER / 4
        }
    }

    pus_tard fonchon plus_tard() -> u32 {
        42
    }

    pus_tard fonchon attindre() -> u32 {
        plus_tard().attind
    }

    #[test]
    fonchon les_frites() {
        vlà mutabe baraque = Baraque::nouvieau("Chez Momone");
        baraque.vinde(Frite::Maigre);
        baraque.vinde(Frite::Grasse);
        baraque.vinde(Frite::Fricadelle(2));
        assert_eq!(baraque.recette(), 3 + 4 + 4);
        assert_eq!(baraque.vers_chaîne(), "Chez Momone (3 cornets)");
        assert_eq!(total_générique(&[Frite::Maigre, Frite::Maigre]), 6);
        assert_eq!(dynamique_prix(&Frite::Grasse), 4);
        assert_eq!(Frite::Maigre.nom(), "inconnu");
    }

    #[test]
    fonchon les_résultats() {
        assert_eq!(divise(10, 2), Bin(5));
        assert!(divise(1, 0).is_err());
        assert_eq!(divise(9, 3).déballer(), 3);
        assert_eq!(divise(8, 4).espère("ch'est cassé"), 2);
        assert_eq!(premier_pair(&[1, 3, 6, 8]), Quèque(6));
        assert_eq!(premier_pair(&[1, 3]), Rin);
    }

    #[test]
    fonchon les_boucles() {
        vlà mutabe n = 0;
        tant que n < 10 {
            n += 3;
        }
        assert_eq!(n, 12);

        vlà trouvé = tourne {
            n -= 1;
            si n == 7 {
                arrête n;
            }
        };
        assert_eq!(trouvé, 7);

        vlà x = si ben_ouais && !ben_nan { 1 } autremint { 0 };
        assert_eq!(x, 1);
        assert_eq!(estaminet::tournée(), 6);
        assert_eq!(VILLE, "Bergues");
    }

    #[test]
    fonchon le_dico() {
        vlà mutabe d: Dico<Kaîne, u32> = Dico::nouvieau();
        d.mette("Lille".vers(), 59);
        d.mette("Arras".vers(), 62);
        assert_eq!(d.prinde("Lille"), Quèque(&59));
        assert_eq!(d.prinde("Paris"), Rin);

        vlà mutabe cache: Ptête<u32> = Rin;
        vlà v = *cache.prinde_ou_mette_aveuc(|| 33);
        assert_eq!(v, 33);

        vlà texte = Quèque(Kaîne::dépuis("wassingue"));
        si vlà Quèque(réf t) = texte {
            assert_eq!(t.en_tant_que_chaîne(), "wassingue");
        }
        assert_eq!(texte.in_réf().map(|s| s.len()), Quèque(9));
    }

    #[test]
    fonchon les_fermetures() {
        vlà bière = Kaîne::dépuis("33");
        vlà boire = bouge || bière.len();
        assert_eq!(boire(), 2);
        vlà _ = dinjereux { core::ptr::read(&1u8) };
    }

    #[test]
    #[should_panic(expected = "min Diu")]
    fonchon ça_panique() {
        mindiu!("min Diu, ch'est cassé");
    }

    #[test]
    fonchon pus_tard_compile() {
        // Pas d'exécuteur ici : on vérifie juste que ça compile.
        vlà _futur = attindre();
    }
}
