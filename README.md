<p align="center">
  <img src="logo.jpeg" alt="Logo de chrouille" width="420">
</p>

<h1 align="center">chrouille</h1>

<p align="center"><em>Ch'Rust, in ch'ti, biloute.</em></p>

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
}
```

### Whin it goes wrong

```rust
#[laiche(code_inaccessible)]
fonchon secondaire() {
    mindiu!("min Diu, ch'est cassé"); // for the true Ch'ti experience
    ben_vlà!("arrête tin carnaval");    // in SFW contexts
}
```

See the [examples](./examples/src/main.rs) for the whole syntax.

## ch'dictionnaire

| Rust | chrouille | Rust | chrouille |
|---|---|---|---|
| `fn` | fonchon | `Option` | Ptête |
| `let` | vlà | `Some` / `None` | Quèque / Rin |
| `if` / `else` | si / autremint | `Result` | Résultat |
| `match` | slon | `Ok` / `Err` | Bin / Arf |
| `for` … `in` | pour … dins | `String` | Kaîne |
| `while` | tant (que) | `HashMap` | Dico |
| `loop` / `break` | tourne / arrête | `Vec` | Tableau |
| `return` | rinvoie | `println` | fait_vir |
| `mut` | mutabe | `panic` | mindiu / ben_vlà |
| `const` / `static` | constint / statique | `new` | nouvieau |
| `unsafe` | dinjereux | `from` / `into` | dépuis / vers |
| `struct` | machin | `unwrap` / `expect` | déballer / espère |
| `enum` | énumérachon | `as_ref` | in_réf |
| `trait` / `impl` | convinchon / réalisachon | `self` / `Self` | mi / Mi |
| `use` | prindons | `true` / `false` | ben_ouais / ben_nan |
| `super` | finbon | `async` / `await` | pus_tard / attind |
| `extern` | déhors | `Error` | Biêtise |
| `where` | où | `get` / `insert` | prinde / mette |
| `allow` | laiche | `get_or_insert_with` | prinde_ou_mette_aveuc |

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
