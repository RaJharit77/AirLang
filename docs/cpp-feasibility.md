# Analyse de compatibilité C++

AirLang génère actuellement du C11 et lie ses programmes avec `gcc`, `cc` ou `clang`. Le runtime est écrit en C et les contrôles de sanitizers utilisent également `-std=gnu11`.

La présence de `g++` sur une machine ne suffit pas à ajouter du C++ au compilateur : il faudrait définir un compilateur C++ distinct, gérer la bibliothèque standard C++, l’ABI et le linkage, puis tester chaque plateforme de release. Cela ajouterait une dépendance et un risque de non-régression sans bénéfice démontré pour le langage.

## Décision de stabilisation

Aucun fichier C++ n’est ajouté dans cette passe. La chaîne C11 reste le contrat de compilation pour préserver la compatibilité et la stabilité à long terme.

Un futur module C++ optionnel devra faire l’objet d’une proposition séparée avec détection `CXX`, linkage explicite, documentation et matrice de tests sur Linux, macOS et Windows. Cette analyse ne promet pas une implémentation C++.
