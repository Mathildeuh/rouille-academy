# ⚔️ Projet : le donjon

Le moteur d'un petit jeu de rôle au tour par tour : personnages, combats et objets. Tout est **déterministe** (pas de hasard) pour que les tests soient fiables.

Code : `projets/donjon/src/lib.rs`, tests : `projets/donjon/tests/`.

## Étape 1 : le personnage

- `est_vivant` : il reste des PV ;
- `subir(puissance)` : dégâts = puissance − défense, **au minimum 1**, et jamais plus que les PV restants ;
- `soigner(montant)` : sans dépasser `pv_max`.

Les entiers non signés (`u32`) ne peuvent pas être négatifs : `self.pv - degats` **panique** en mode debug si `degats` dépasse `self.pv` ! Utilise les méthodes sûres :

```rust
puissance.saturating_sub(self.defense)   // s'arrête à 0 au lieu de paniquer
x.max(1)                                 // au moins 1
x.min(self.pv)                           // au plus pv
```

## Étape 2 : le combat

`combat(&mut a, &mut b)` prend **deux** références mutables vers deux personnages différents : c'est autorisé, puisque ce sont deux valeurs distinctes.

Boucle `loop` : `a` frappe `b` ; si `b` est mort, `a` gagne ; sinon `b` riposte ; si `a` est mort, `b` gagne. Compte les tours !

## Étape 3 : l'inventaire

`Objet` est un enum avec des données. `utiliser(index)` :

1. vérifie que l'index existe (sinon `Err("objet introuvable".to_string())`) ;
2. retire l'objet avec `self.inventaire.remove(index)` : on récupère sa **possession** ;
3. applique son effet avec un `match`.

> 🏁 Bonus : ajoute des monstres avec un trait `Combattant`, de l'expérience et des niveaux, ou un donjon de plusieurs salles à traverser. Et pourquoi pas un vrai jeu en terminal ?
