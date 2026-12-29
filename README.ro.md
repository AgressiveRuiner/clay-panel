# ClayPanel

[Русский](README.md) · [English](README.en.md) · **Română**

Un panou de control întunecat pentru Windows 11. Un singur exe în Rust, fără instalare și fără drepturi de administrator.

![Acasă](docs/home.png)

![](docs/programs.png)

![](docs/mouse.png)

- Cele opt secțiuni cunoscute și toate elementele panoului standard
- Căutare în elemente și în sarcinile Windows. Începeți pur și simplu să tastați
- Panourile altor programe apar într-o secțiune separată
- Elemente recente, spațiu pe disc și memorie

Mouse-ul, tastatura, alimentarea, Explorer, efectele, schemele de sunete, formatele, ceasurile și tastele adezive se reglează direct în program: modificările se aplică imediat și pot fi anulate. Tot acolo sunt listele de programe, servicii, conexiuni și parole salvate, cu căutare și acțiuni. Pentru rest se deschide pagina din Setări sau, dacă nu există, fereastra clasică; aceste elemente sunt listate separat. Scutul marchează elementele care cer drepturi de administrator.

## Pornire

Descărcați `claypanel.zip` din [versiuni](https://github.com/AgressiveRuiner/clay-panel/releases/latest), dezarhivați și porniți `claypanel.exe`. `install.cmd` adaugă o scurtătură în meniul Start, `install.cmd -Remove` o elimină. Panoul standard rămâne neschimbat.

Taste: săgețile și Enter aleg un rezultat, Esc golește căutarea și revine la pagina principală.

`claypanel.exe --report fișier.json` scrie ce elemente există în acest Windows. Doar citire.

## Compilare

`cargo build --release`

Licență MIT. Fontul Onest: SIL Open Font License, `assets/OFL.txt`. Proiectul nu are legătură cu Microsoft.
