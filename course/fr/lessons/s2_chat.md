# 💬 Saison 2 : le serveur de chat

Deuxième projet ouvert : le cœur d'un serveur de discussion, façon IRC. Des clients se connectent, choisissent un pseudo, rejoignent des salons et se parlent.

Pas de réseau ici : le serveur reçoit des lignes de texte et renvoie la liste des messages à envoyer (`Vec<Envoi>`). Toute la logique se teste sans ouvrir un seul port.

Code : `projets/chat/src/lib.rs`, tests : `projets/chat/tests/`.

## Étape 1 : les commandes

`analyser(ligne)` transforme ce qu'un client tape en `Commande` : `/nick`, `/join`, `/msg`, `/quit`, ou un simple message. `strip_prefix('/')` et `split_once(' ')` font l'essentiel du travail :

```rust
let Some(reste) = ligne.strip_prefix('/') else {
    return Ok(Commande::Message(ligne.to_string()));
};
```

## Étape 2 : les clients

Le `Serveur` garde ses clients (pseudo et salon) : c'est à toi de choisir ses champs. Une `BTreeMap<ClientId, Client>` les garde triés par numéro, ce qui rend l'ordre des envois prévisible.

Un pseudo est unique : avant de l'accepter, vérifie qu'aucun **autre** client ne l'a.

## Étape 3 : le routage

Qui reçoit quoi ? Un message part vers les autres clients du même salon, un `/msg` vers une seule personne, et un `/quit` prévient le salon. Attention à l'emprunteur : lire `self.clients` pendant qu'on le modifie ne passe pas. Copie d'abord ce qu'il te faut (le pseudo, le salon), puis modifie.

> 🏁 Bonus : le vrai serveur. Un `std::net::TcpListener`, un thread par client et un `Arc<Mutex<Serveur>>` partagé : chaque ligne reçue passe par `traiter`, et chaque `Envoi` part sur la bonne connexion. Teste-le avec `telnet localhost 6667`.
