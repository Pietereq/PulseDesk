# Rozszerzenie PulseDesk

Podaje PulseDesk domenę aktywnej karty, dzięki czemu strony nie są zgadywane po tytule.
Dane trafiają tylko pod adres `127.0.0.1` na tym komputerze. Okna prywatne są pomijane.

1. W PulseDesk włącz **Ustawienia → Prywatność → Odbieraj domenę aktywnej karty**.
2. Dodaj rozszerzenie do przeglądarki:
   - **Chrome, Edge, Brave, Opera, Vivaldi:** otwórz `chrome://extensions`, włącz *Tryb dewelopera*, kliknij *Załaduj rozpakowane* i wskaż ten folder.
   - **Firefox, Zen:** otwórz `about:debugging#/runtime/this-firefox`, kliknij *Tymczasowo załaduj dodatek* i wskaż `manifest.json`. Taki dodatek znika po zamknięciu przeglądarki; na stałe wymaga podpisu Mozilli.

Znane strony (YouTube, GitHub itd.) mają gotowe kategorie. Inną domenę dodasz w **Ustawienia → Reguły i wykluczenia**, wybierając *Domena strony*.
