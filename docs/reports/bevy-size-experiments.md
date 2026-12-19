# Bevy'nin konsol programındaki boyutu: deneyler ve sonuçlar

Bu rapor, bevy-ps2'nin konsol programlarını küçültmek için yapılan işi ve denemeleri
anlatır: ne denendi, ne kazandırdı, neye mal oldu. Karar kullanıcınındır; rapor bir
öneriyle biter.

Rakamların nereden geldiği her yerde yazılıdır:

- **Boyutlar:** Mac'te, konsolun gerçek araç zinciriyle bağlanmış programlardan
  (`tools/elf-size.py`, KiB). Konsol makinesindeki (Raspberry Pi) derlemeler aynı
  dallarda bayt bayt aynı çıktı.
- **Kare süreleri:** gerçek bir PlayStation 2'de (SCPH-70004), Pebble Rally'nin
  100–700. kareleri arasındaki ortalama kare işi (kare günlüğü, `frame-log`), kimse
  kola dokunmadan. Taban üç kez koşuldu: ortalama en fazla 25 µs (%0,35) oynadı.
- Bilgisayarda ya da yorumlayıcıda alınmış hiçbir sayı burada konsol ölçümü olarak
  yazılmamıştır.

## 1. Sorun

Konsol programı (ELF) PS2'nin 32 MB belleğine kod, veri ve oyunun her şeyiyle birlikte
sığmak zorunda; motorun bütçesi bir program için 4.096 KiB. Yeni özellikler (sis,
parçacıklar, UI, seviyeler, kameralar...) eklendikçe programlar büyüdü ve vitrin oyunu
Gleamway bütçeyi aştı:

| | `quads` | `rally` | `gleamway` |
|---|---|---|---|
| Sürüm 0.10.1 | 2.316 KiB | 2.647 KiB | — |
| Yeni özelliklerden sonra | 2.922 KiB | 3.089–3.099 KiB | 4.314–4.324 KiB (bütçeyi aşıyor) |

**Nedeni:** her özellik kendi sistemlerini motorun ana eklentisine (`Ps2Plugin`) ve
kendi sorgularını çizim fonksiyonuna ekliyordu. Bu ikisi her oyunda olduğu için,
bağlayıcı (linker) kullanılmayan özelliklerin kodunu da atamıyordu. Basit bir örnek:
yalnızca dört renkli kare çizen `quads`, hiç kullanmadığı sis, parçacık ve çarpışma
kodunu da taşıyordu. Bağlayıcının haritaları bunu gösterdi: `quads`'ın kod bölümü
(`.text`) 2.063.628 bayttan 2.660.020 bayta çıkmıştı.

## 2. `develop`'a girenler

1. **Her oyun yalnızca kullandığı özelliğin kodunu taşıyor (job'lar).** Bir özelliğin
   her karede yapacağı iş artık bir "job": bileşeni ilk eklendiğinde ya da metodu ilk
   çağrıldığında listeye yazılıyor. Yirmi kadar sistemin yerini üç çalıştırıcı aldı.
   Sonuç: `quads` 2.348, `rally` 2.824, `gleamway` 3.707 KiB (yeniden bütçede).
2. **`small_app()`:** Bevy'nin uygulamasını yansıma tür listesi boş olarak kuruyor;
   Gleamway'de yaklaşık 400 KB.
3. **Boyut bekçisi (size guard) CI'da:** `hello`, `quads` ve `rally` kayıtlı boyutlarını
   aşarsa CI düşüyor; her şeyi taşıyan bir değişiklik bir daha fark edilmeden girmez.
4. **Derleyen makinenin yolları programdan çıkarıldı:** programlar kullanıcı adını içeren
   ev klasörü yollarını taşıyordu; artık `/home`, `/cargo`, `/rustc` gibi nötr adlar
   var. Yan etkisi: boyutlar her makinede aynı.

## 3. Deneyler

Her deney aynı tabandan (`exp/size-base`: `rally` 2.824, `quads` 2.348, `gleamway`
3.707 KiB) kendi dalında yapıldı ve ayrı bir ajanca ölçüldü. Hepsinde PC ve web
sağlama toplamları ile kontroller değişmedi.

### Bevy tarafında dört değişiklik

- **Yansımayı kapatmak (reflection).** Yansıma, Bevy'nin türleri adlarıyla bulabilmesini
  sağlayan bir sistem (editörler, kayıt dosyaları için). Hiçbir oyunumuz kullanmıyor ama
  Bevy'nin girdi crate'i (`bevy_input` 0.20.1) bir satırda onu koşulsuz içe aktardığı
  için kapatılamıyordu. Tek satırlık bir yamayla (`patches/bevy_input/`) kapandı.
  Kazanç: `rally` −427, `quads` −429 KiB (`bevy_reflect` 226, `erased_serde` 118 KiB
  gitti). Kaybedilen: yansıma isteyen bir oyun `bevy_ps2`'nin `reflect` özelliğini
  açmalı.
- **Zaman eklentisinin yalnızca gereken kısmı (`TimePlugin`).** Aynı kaynaklar ve
  sistemler motor tarafından doğrudan kuruldu; yalnızca program kapanırken çalışan bir
  sistem çıkarıldı. Gecikmeli komutlar (`tweens` örneği kullanıyor) korundu. Kazanç:
  `rally` −75 KiB; bunun yarısı `init_resource` yerine `insert_resource` kullanmaktan.
- **Oyun kolu Bevy'nin girdi eklentisi olmadan (`InputPlugin`).** Motor Bevy'nin
  `Gamepad` bileşenini kendisi dolduruyor; oyunlar aynı şekilde okuyor. Kazanç: −132
  KiB. Kaybedilen: `GamepadSettings` (basma eşiği gibi ayarlar) artık etkisiz; hiçbir
  oyun kullanmıyordu.
- **Ebeveyn kontrolünü çıkarmak.** Bevy, bir alt nesnenin üst nesnesinde konum
  bileşeni yoksa uyarı yazan bir gözlemci (observer) ekliyor. Motorda bu uyarıyı ekrana
  yazan bir kaydedici olmadığı için uyarı hiçbir platformda görünmüyordu. Programdaki tek
  gözlemci olduğundan, o gidince Bevy'nin bütün gözlemci düzeni de gitti: −96 KiB.
  Koşul: bir oyun gözlemci kullanırsa bu kodun çoğu geri gelir.

Dördü birlikte: `rally` 2.111, `quads` 1.633, `gleamway` 3.400 KiB (−%25).

### Derleyici ayarı (yalnızca konsol derlemesi)

`opt-level` derleyiciye "hız mı, boyut mu" diye verilen talimat. Bugün `2` (hız):
derleyici küçük fonksiyonları çağrıldıkları her yere kopyalıyor (inlining), döngüleri
açıyor. `"z"` (boyut) bunları neredeyse hiç yapmıyor. Bevy'nin ECS'i her bileşen ve
sorgu türü için ayrı kopyalar ürettiğinden en çok o küçülüyor.

- **`"z"` her yerde:** `rally` 1.585 KiB (−%44).
- **`"z"` ve tek kod üretim birimi (`codegen-units = 1`):** 1.483 KiB (−%47).
- **`"z"`, ama her karede çalışan kod hızda:** grafik paketleri, çalışma zamanı,
  matematik, bellek kopyalama ve motorun 22 sıcak fonksiyonu (`#[optimize(speed)]`)
  hız ayarında. 1.626 KiB (−%42). Bu ayarın derleyicinin son birleştirme adımında
  (LTO) kaybolmadığı derleyici çıktısında doğrulandı.

### `Transform` düzeni (VU0 hazırlığı, boyut için değil)

Bevy'nin `Transform`'una `#[repr(C)]` (tek satırlık yama, `patches/bevy_transform/`):
konsolda alanlar konum 0, dönüş 16, ölçek 32. baytta; üçü de 16 baytlık sınırda, VU0
her birini tek komutla yükleyebilir. +2 KiB. VU0 işi yapılacağı için tutulacak.

## 4. Sonuçlar tek tabloda

| Değişiklik | Kazanç, `rally` | Kazanç, `quads` | Konsolda kare süresi (`rally`) | Sağlama toplamları | Öneri |
|---|---|---|---|---|---|
| Job'lar, `small_app`, yollar (`develop`'ta) | 3.089 → 2.824 KiB | 2.922 → 2.348 KiB | 7,15 ms (taban) | aynı | alındı |
| Yansıma kapalı | −427 KiB | −429 KiB | tek başına ölçülmedi | aynı | al |
| Zaman eklentisinin gereken kısmı | −75 KiB | −73 KiB | tek başına ölçülmedi | aynı | al |
| Oyun kolu eklentisiz | −132 KiB | −132 KiB | tek başına ölçülmedi | aynı | al |
| Ebeveyn kontrolü yok | −96 KiB | −97 KiB | tek başına ölçülmedi | aynı | al |
| **Bu dördü birlikte** | **−712 KiB (2.111)** | **−717 KiB (1.633)** | **6,96 ms (−%2,5)** | aynı | **al** |
| `"z"` her yerde | −1.238 KiB | −994 KiB | 9,68 ms (+%34) | konsolda `rally` kontrolleri geçti | alma |
| `"z"`, tek kod üretim birimi | −1.340 KiB | −1.086 KiB | 9,57 ms (+%34) | aynı | alma |
| `"z"`, karedeki kod hızda | −1.197 KiB | −962 KiB | 7,76 ms (+%8,6) | aynı | isteğe bağlı |
| Aynısı, bütün `bevy_ps2` hızda | −631 KiB | ölçülmedi | 7,48 ms (+%4,7) | aynı | alma |
| **Dördü + "karedeki kod hızda" (birleşik)** | **−1.535 KiB (1.288)** | **−1.301 KiB (1.049)** | **7,60 ms (+%6,4)** | aynı | **isteğe bağlı** |
| `Transform` düzeni | +2 KiB | +2 KiB | ölçülmedi | aynı | al (VU0 için) |

Bu tablodaki kazançlar konsol makinesinin ölçtüğü tabana (`rally` 2.823, `quads` 2.350 KiB) göredir; tek tek Bevy değişikliklerininki Mac'teki tabana (2.824 / 2.348) göre.

Sekiz konsol koşusunun hepsinde `rally`'nin 8 kontrolü geçti ve ortalama üçgen sayısı
aynıydı (1.043): hepsi aynı yarışı çiziyor. Gleamway her dalda bütçeye sığıyor.

## 5. Ne işe yaramadı

- **`"z"` her yerde:** program yarıya iniyor ama kare üçte bir uzuyor; çoğu 3D çizimde
  (4,34 → 5,89 ms). Üçgen başına çağrılan küçük fonksiyonlar artık satır içi değil ve
  her çağrının bedeli var. Küçülen kodun 16 KB'lık komut önbelleğine daha iyi sığması
  bunu telafi etmedi.
- **Tek kod üretim birimi:** 100 KiB daha küçültüyor ama hıza bir şey katmıyor ve
  derlemeyi yavaşlatıyor.
- **Bütün `bevy_ps2`'yi hızda derlemek:** kaybı +%8,6'dan +%4,7'ye indiriyor ama
  programa 566 KiB geri ekliyor; Bevy'nin genel kodu motorun içinde üretildiği için
  motorla birlikte büyüyor.

## 6. Ölçülmeyenler

- Dört Bevy değişikliğinin konsoldaki hızı tek tek ölçülmedi; yalnızca birlikte (−%2,5).
  Bu dalların GitHub'da kopyası yok.
- `Transform` düzeninin konsoldaki hızı ölçülmedi; VU0 dalıyla birlikte ölçülüyor.
- Birleşik dalda bütün örneklerin konsol testi kullanıcının isteğiyle atlandı. PC ve
  web'de CI koştu; birleşik dalda boyut bekçisi beklendiği gibi düşüyor (`hello`
  derleyici ayarıyla 3,4 KB büyüyor), ayar seçilince rakamları yeniden kaydedilecek.
- Bilgisayarda ya da yorumlayıcıda alınan hiçbir süre burada kullanılmadı.

## 7. Öneri

İki seçenek:

1. **Yalnızca dört Bevy değişikliği** (`exp/size-code`): programlar %25 küçük
   (`rally` 2.111 KiB), kare %2,5 hızlı. Kaybedilen bir şey yok denecek kadar az.
2. **Dört değişiklik ve derleyici ayarı** (`exp/size-combined`): programlar %54 küçük
   (`rally` 1.288 KiB), kare %6,4 yavaş (+0,45 ms; 20 ms'lik bir karenin %2'si).

Önerim: **birinci seçenek varsayılan olsun**, derleyici ayarı da bir oyunun açabileceği
bir seçenek olarak kalsın (örneğin `./x ps2 <oyun> --small`). Böylece belleği daralan
bir oyun 823 KiB daha kazanabilir, hız isteyen hiçbir şey kaybetmez. Her iki durumda
`Transform` düzeni eklenir ve boyut bekçisinin rakamları yeniden kaydedilir.
