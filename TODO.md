# argasm — plan projektu

**Cel:** stworzenie biblioteki Rust do definiowania, parsowania i odczytywania argumentów CLI.

**Zakres wersji:** `v0.1.0`  
**Założenia:** builder pattern, typowanie przez `FromStr`, osobny obiekt `Matches`.

---

## 1. Fundamenty

- [ ] Utworzyć projekt biblioteki `argasm`.
- [ ] Przygotować strukturę modułów.
- [ ] Zdefiniować strukturę `Parser`.
- [ ] Zdefiniować strukturę `Argument`.
- [ ] Zdefiniować strukturę `Matches`.
- [ ] Zdefiniować sposób opisywania typów argumentów.
- [ ] Zdefiniować typ błędów `ParseError`.
- [ ] Przygotować podstawowe testy jednostkowe.

## 2. Definiowanie argumentów

Zastosować **builder pattern**, aby konfiguracja była czytelna i łatwa do rozszerzania.

- [ ] Dodawanie argumentu przez `parser.argument("name")`.
- [ ] Obsługa krótkiej nazwy, np. `-v`.
- [ ] Obsługa długiej nazwy, np. `--verbose`.
- [ ] Dodawanie opisu argumentu.
- [ ] Oznaczanie argumentu jako wymaganego.
- [ ] Ustawianie wartości domyślnej.
- [ ] Obsługa flag (`bool`).
- [ ] Obsługa opcji przyjmujących wartość.
- [ ] Obsługa argumentów pozycyjnych.
- [ ] Walidacja konfiguracji, np. wykrywanie powielonych nazw.

Przykładowy kształt API:

```rust
parser
    .argument("verbose")
    .short('v')
    .long("verbose")
    .description("Enable verbose output")
    .flag();
```

## 3. Parsowanie argumentów

- [ ] Parsowanie argumentów procesu z `std::env::args()`.
- [ ] Udostępnienie metody przyjmującej własną listę argumentów, aby łatwo testować parser.
- [ ] Rozpoznawanie krótkich i długich nazw.
- [ ] Odczytywanie wartości opcji.
- [ ] Obsługa argumentów pozycyjnych.
- [ ] Obsługa flag.
- [ ] Wykrywanie nieznanych argumentów.
- [ ] Wykrywanie brakujących wartości.
- [ ] Wykrywanie brakujących argumentów wymaganych.
- [ ] Określenie zachowania przy powtórzonych argumentach.
- [ ] Zwracanie błędów przez `Result`, bez niepotrzebnego `panic!`.

## 4. Typowanie i odczytywanie wartości

Typ wartości powinien być deklarowany podczas konfiguracji. Konwersję tekstu oprzeć na `std::str::FromStr`.

- [ ] Umożliwić deklarowanie typu argumentu, np. `String`, `u16` lub `bool`.
- [ ] Przechowywać sparsowane wartości w `Matches`.
- [ ] Dodać generyczne pobieranie wartości, np. `matches.get::<u16>("port")`.
- [ ] Obsłużyć błędy konwersji.
- [ ] Udostępnić sprawdzanie, czy argument został podany.
- [ ] Ustalić i przetestować zachowanie wartości domyślnych.

Przykładowe użycie:

```rust
let matches = parser.parse()?;

let port: u16 = matches.get("port")?;
let verbose: bool = matches.get("verbose")?;
```

Nie implementować na początku osobnego `assign_to_var()`: zwykłe przypisanie wyniku `get()` do zmiennej wystarczy.

## 5. Automatyczny help

- [ ] Automatycznie obsługiwać `-h` i `--help`.
- [ ] Generować sekcję `Usage`.
- [ ] Generować sekcję `Arguments`.
- [ ] Generować sekcję `Options`.
- [ ] Wyświetlać opisy i informacje o wymaganych wartościach.
- [ ] Uwzględniać wartości domyślne.
- [ ] Wyrównywać kolumny w czytelny sposób.
- [ ] Dodać opcjonalny opis programu.
- [ ] Dodać obsługę `--version`.

Help powinien być generowany na podstawie konfiguracji parsera — bez ręcznego utrzymywania osobnego tekstu pomocy.

## 6. Obsługa błędów

- [ ] Brak wymaganego argumentu.
- [ ] Nieznany argument.
- [ ] Brak wartości dla opcji.
- [ ] Nieprawidłowa wartość lub typ.
- [ ] Powtórzony argument, jeśli powtórzenia są niedozwolone.
- [ ] Niepoprawna konfiguracja argumentów.

## 7. Testy

- [ ] Testy krótkich i długich nazw.
- [ ] Testy flag.
- [ ] Testy opcji z wartościami.
- [ ] Testy argumentów pozycyjnych.
- [ ] Testy wartości domyślnych.
- [ ] Testy argumentów wymaganych.
- [ ] Testy konwersji typów.
- [ ] Testy błędów parsowania.
- [ ] Testy generowania help.
- [ ] Testy przypadków brzegowych.

## 8. Dokumentacja i przygotowanie wydania

- [ ] Dokumentacja publicznych struktur i metod (`///`).
- [ ] Przykłady użycia.
- [ ] README.
- [ ] Licencja.
- [ ] `cargo fmt --all -- --check`.
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`.
- [ ] `cargo test --all`.
- [ ] Sprawdzenie biblioteki w osobnym projekcie.
- [ ] Utworzenie tagu `v0.1.0`.

---

## Proponowana struktura katalogów

```text
argasm/
├── src/
│   ├── lib.rs
│   ├── parser.rs
│   ├── argument.rs
│   ├── matches.rs
│   ├── error.rs
│   └── help.rs
├── tests/
│   └── parser.rs
├── Cargo.toml
└── README.md
```
