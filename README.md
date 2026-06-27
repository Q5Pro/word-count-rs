# 📊 word-count-rs

Gelişmiş metin istatistikleri hesaplayan komut satırı aracı. Kelime/
karakter/cümle/paragraf sayısı, okuma süresi tahmini ve en sık
kullanılan kelimeleri gösterir.

## Özellikler

- 🔢 Karakter (boşluklu/boşluksuz), kelime, cümle, paragraf sayısı
- ⏱️ Okuma süresi tahmini (özelleştirilebilir okuma hızı ile)
- 📈 Ortalama kelime uzunluğu
- 🏆 En sık kullanılan kelimeler (kısa bağlaçlar otomatik filtrelenir)
- 📥 Dosya veya stdin girdisi
- 🪶 Sıfır harici bağımlılık

## Kurulum

```bash
cargo build --release
```

## Kullanım

```bash
# Temel analiz
word-count-rs makale.txt

# En sık kullanılan 10 kelimeyi göster
word-count-rs makale.txt --top-words 10

# Okuma hızını özelleştir (varsayılan: 200 kelime/dk)
word-count-rs makale.txt --wpm 250

# Stdin ile
echo "merhaba dünya" | word-count-rs --stdin
```

| Parametre | Açıklama | Varsayılan |
|---|---|---|
| `--top-words` | En sık kullanılan kelime sayısı | 5 |
| `--wpm` | Okuma hızı tahmini (dakikada kelime) | 200 |
| `--stdin` | Girdiyi stdin'den oku | kapalı |

## Örnek çıktı

```
📊 word-count-rs

Karakter sayısı (boşluklu):    164
Karakter sayısı (boşluksuz):   137
Kelime sayısı:                 25
Cümle sayısı:                  7
Paragraf sayısı:               3
Ortalama kelime uzunluğu:      5.5 karakter
Tahmini okuma süresi:          0 dk 8 sn (dakikada 200 kelime hızında)

En sık kullanılan kelimeler (3+ harfli):
  cümle                3
  ikinci               2
```

## Doğruluk doğrulaması

Kelime sayısı sistemin `wc -w` komutuyla, karakter sayısı (Unicode
karakter bazında) Python'ın `len()` fonksiyonuyla **birebir eşleşecek
şekilde** doğrulanmıştır. (Not: sistemin `wc -c` komutu byte sayar,
Türkçe gibi multi-byte UTF-8 karakterler içeren metinlerde bu doğal
olarak farklı bir sayı verir — karakter sayısı değil.)

## Lisans

MIT


---

> Made in [discord.gg/codeshare](https://discord.gg/codeshare) · [astra-dev.com.tr](https://astra-dev.com.tr)
