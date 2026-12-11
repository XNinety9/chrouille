# chrouille

Aren't you _fin tired_ of writing Rust programs in English? Is even
[rouille](https://github.com/bnjbvr/rouille) too posh for you? Do you miss the
beffroi, the frites and the ducasse?

**chrouille** (_ch'rouille_, Ch'ti for _the Rust_) lets you write Rust programs
in Ch'ti, the Picard dialect spoken in the Nord–Pas-de-Calais, with Ch'ti
keywords and Ch'ti idioms. It's a fork of [rouille](https://github.com/bnjbvr/rouille),
the French Rust.

Ch'ti Rust is fully compatible with English-Rust, so you can mix both, just
like you mix a welsh with a 33 of beer.

### convinchon et réalisachon (aka trait and impl)

```rust
chrouille::chrouille! {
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
}
```

### Whin it goes wrong

```rust
#[légal(code_inaccessible)]
fonchon secondaire() {
    mindiu!("min Diu, ch'est cassé"); // for the true Ch'ti experience
    oups!("arrête tin carnaval");    // in SFW contexts
}
```

See the [examples](./examples/src/main.rs) for the whole syntax.

## ch'dictionnaire

| Rust | chrouille | Rust | chrouille |
|---|---|---|---|
| `fn` | fonchon | `Option` | PeutÉte |
| `let` | soét | `Some` / `None` | Quèque / Rin |
| `if` / `else` | si / autermint | `Result` | Résultat |
| `match` | slon | `Ok` / `Err` | Bin / Arf |
| `for` … `in` | pour … dins | `String` | Kaîne |
| `while` | tant (que) | `HashMap` | Dictionnaire |
| `loop` / `break` | tourne / arrête | `Vec` | Tableau |
| `return` | rinvoie | `println` | moutre |
| `mut` | mutabe | `panic` | mindiu / oups |
| `const` / `static` | constint / statique | `new` | nouvieau |
| `unsafe` | dinjereux | `from` / `into` | dépuis / vers |
| `struct` | machin | `unwrap` / `expect` | déballer / suppose |
| `enum` | énumérachon | `as_ref` | in_réf |
| `trait` / `impl` | convinchon / réalisachon | `self` / `Self` | mi / Mi |
| `use` | prindons | `true` / `false` | ouais / nan |
| `super` | finbon | `async` / `await` | asynchrone / attind |

Everything else is the same as in [rouille](https://github.com/bnjbvr/rouille).

## les contributions

Feel free to throw in a few identifiers and open a pull-request against the
`principale` branch. Identifiers must be valid Rust identifiers, so no
apostrophes: `ch'est` won't fly, sorry.

## un grand merci

- [@bnjbvr](https://github.com/bnjbvr) and the rouille contributors, for the
  original joke.
- [@VentGrey](https://twitter.com/VentGrey) for the rouille logo!

## la license

[License Publique Rien à Branler](http://sam.zoy.org/lprab/),
_le_ official translation of the [WTFPL](http://www.wtfpl.net/)
by the same author, like rouille.
