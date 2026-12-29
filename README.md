# Neige

Un fond d’écran animé pour Windows. Les flocons s’accumulent au bas du bureau et le vent les soulève par rafales. Passe la souris dans la neige pour y creuser un sillon et regarde les bords se reformer.

![Chute de neige, sillage de la souris puis rafales au-dessus des congères](docs/neige.gif)

**[Télécharger Neige.exe pour Windows x64](https://github.com/BaptisteT31/Neige/releases/latest/download/Neige.exe)** · [Toutes les versions](https://github.com/BaptisteT31/Neige/releases)

## Utilisation

1. Place `Neige.exe` dans le dossier de ton choix et lance-le.
2. Affiche le bureau avec **Windows + D**. Balaie les flocons pour créer des tourbillons. Un geste rapide produit un sillage plus large.
3. Clique sur le flocon dans la zone de notification, près de l’horloge, pour déclencher une tempête, repartir d’un sol nu, mettre en pause ou quitter.

Le lancement à l’ouverture de session est facultatif. Pour déplacer l’exécutable, désactive cette option dans le menu, puis réactive-la depuis son nouvel emplacement.

## Plusieurs écrans

Chaque écran a son propre relief. Le vent et les tempêtes sont communs. Lorsqu’une fenêtre recouvre le bureau d’un écran, Neige suspend le calcul et le dessin sur cet écran. Si tous les bureaux sont cachés, la simulation entière s’arrête jusqu’au prochain contrôle de visibilité.

Neige vérifie 45 points par écran environ deux fois par seconde. Une très fine bande de bureau visible entre ces points peut donc passer inaperçue. L’animation vise 12 images/s au calme et 30 pendant les tempêtes ou dans le sillage de la souris.

## Compiler sous Windows

Installe Rust avec la chaîne MSVC, les outils de compilation Visual Studio pour C++ et le SDK Windows. Depuis le dossier du projet, lance les commandes suivantes dans PowerShell.

```powershell
.\build.cmd
.\Neige.exe
```

Le projet utilise la bibliothèque standard de Rust et les API Windows. Le script intègre le manifeste de gestion du DPI dans l’exécutable.

### Tester la simulation

```powershell
rustc --edition 2021 --test -O sim.rs -o neige-tests.exe
.\neige-tests.exe
```

### Commandes utiles

| Commande | Effet |
| --- | --- |
| `.\Neige.exe --storm` | Déclenche une tempête dans l’instance active. |
| `.\Neige.exe --quit` | Ferme l’instance active. |
| `.\Neige.exe --always` | Au lancement, force le calcul sur tous les écrans, même si le bureau est couvert. Réservé aux essais de charge. |
