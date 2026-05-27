# epos-b20-mute — notes pour Claude

## Objet du projet

Pont userspace entre le bouton mute de l'EPOS B20 (rapports HID vendor,
interface 3) et un evenement `KEY_MUTE` synthetique via uinput.

## Fichiers cles

| Fichier | Role |
|---|---|
| `src/main.rs` | Daemon Rust — lecture hidraw, emission uinput |
| `Cargo.toml` | Crate `evdev = "0.12"`, profil release optimise |
| `Makefile` | `make` / `sudo make install` / `sudo make uninstall` |
| `70-epos-b20-mute.rules` | Udev : symlink `/dev/epos-b20-mute` + acces uaccess |
| `uinput.conf` | `/etc/modules-load.d/` : charge le module `uinput` au boot |
| `epos-b20-mute.service` | Unite systemd user installee dans `/usr/lib/systemd/user/` |
| `README.md` | Instructions d'installation concises |
| `HANDOFF.md` | Notes d'investigation completes (USB ID, captures HID, conception) |

## Protocole HID

Rapports mute sur `/dev/epos-b20-mute` (-> hidraw interface 3) :

```
80 02 00 FF   # etat : non-mute
80 02 01 FF   # etat : mute
```

Le pattern de correspondance est `buf[0]==0x80 && buf[1]==0x02 && buf[3]==0xFF`.
`buf[2]` est l'etat courant (0 ou 1). Les rapports sont des etats, pas des fronts.

## Piege udev — ENV{} et non ATTRS{}

La regle udev matche sur `ENV{ID_VENDOR_ID}`, `ENV{ID_MODEL_ID}` et
`ENV{ID_USB_INTERFACE_NUM}` (peuples par le builtin `usb_id` de
`60-persistent-hidraw.rules`). **Ne pas utiliser `ATTRS{}` pour combiner
`idVendor`/`idProduct` avec `bInterfaceNumber`** : ces trois attributs
appartiennent a des noeuds sysfs differents (`bInterfaceNumber` est sur
le noeud USB interface `1-N:1.3`, `idVendor`/`idProduct` sur le noeud
USB device `1-N`, un niveau au-dessus). Udev ancre la recherche ATTRS au
premier noeud qui matche et ne peut ensuite que remonter — croiser les
deux niveaux fait echouer silencieusement la regle entiere.

## Conventions

- Toutes les fonctions font < 20 lignes (decomposer sinon).
- Ordre general -> specifique dans le fichier (`main` avant `run_session` avant helpers).
- Messages de log en anglais.
- Pas d'emoji dans les messages de log.
