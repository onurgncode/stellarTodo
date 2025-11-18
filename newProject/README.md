# To-Do Chain - Soroban Smart Contract

Basit bir To-Do uygulaması. Görevler Stellar blockchain üzerinde saklanır.

## 📋 Özellikler

- ✅ **AddTask** - Yeni görev ekleme
- ✅ **CompleteTask** - Görevi tamamlama
- 📖 **GetTask** - Görev detaylarını görüntüleme
- 📊 **GetTaskCount** - Toplam görev sayısını öğrenme

## 🏗️ Proje Yapısı

```
.
├── contracts
│   └── hello-world
│       ├── src
│       │   ├── lib.rs      # Ana contract kodu
│       │   └── test.rs      # Test dosyası
│       └── Cargo.toml
├── Cargo.toml
└── README.md
```

## 🚀 Kurulum

### Gereksinimler

- Rust (en son sürüm)
- Stellar CLI (`stellar`)
- Rust target: `wasm32v1-none`

### Target Kurulumu

```bash
rustup target add wasm32v1-none
```

## 🔨 Build

Contract'ı build etmek için:

```bash
stellar contract build
```

Build sonrası WASM dosyası şu konumda oluşur:
```
target/wasm32v1-none/release/todo_chain.wasm
```

## 📦 Deploy

### Testnet'e Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/todo_chain.wasm \
  --source-account hesaptest \
  --network testnet \
  --alias todo_chain
```

**Contract ID:** `CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52`

## 📡 Contract Fonksiyonları

### 1. add_task

Yeni bir görev ekler.

**Parametreler:**
- `description: String` - Görev açıklaması

**Dönen Değer:**
- `u32` - Oluşturulan görevin ID'si

**Örnek Kullanım:**
```bash
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  add_task \
  --description "Market alışverişi yap"
```

### 2. complete_task

Bir görevi tamamlandı olarak işaretler.

**Parametreler:**
- `task_id: u32` - Tamamlanacak görevin ID'si

**Dönen Değer:**
- `bool` - `true` (başarılı) veya `false` (görev bulunamadı/zaten tamamlanmış)

**Örnek Kullanım:**
```bash
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  complete_task \
  --task_id 1
```

### 3. get_task

Belirtilen ID'ye sahip görevin detaylarını getirir.

**Parametreler:**
- `task_id: u32` - Görev ID'si

**Dönen Değer:**
- `Option<Task>` - Görev bulunursa Task struct'ı, bulunamazsa `None`

**Task Struct:**
```rust
{
  id: u32,
  description: String,
  completed: bool
}
```

**Örnek Kullanım:**
```bash
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  get_task \
  --task_id 1
```

**Örnek Çıktı:**
```json
{
  "id": 1,
  "description": "Market alışverişi yap",
  "completed": false
}
```

### 4. get_task_count

Toplam görev sayısını döndürür.

**Parametreler:**
- Yok

**Dönen Değer:**
- `u32` - Toplam görev sayısı

**Örnek Kullanım:**
```bash
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  get_task_count
```

## 🧪 Test

Contract testlerini çalıştırmak için:

```bash
cd contracts/hello-world
cargo test
```

## 📝 Kullanım Senaryosu

```bash
# 1. Yeni görev ekle
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  add_task \
  --description "Kod yazmayı öğren"

# Çıktı: 1 (görev ID'si)

# 2. Görev detaylarını görüntüle
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  get_task \
  --task_id 1

# 3. Görevi tamamla
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  complete_task \
  --task_id 1

# Çıktı: true

# 4. Toplam görev sayısını kontrol et
stellar contract invoke \
  --id CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52 \
  --source-account hesaptest \
  --network testnet \
  -- \
  get_task_count

# Çıktı: 1
```

## 🔗 Contract Bilgileri

- **Contract ID:** `CCSJ52KPHXTGIX2DCETQW3YY47SQHGCK3MRHWB2GUNTDZOP4QF5VFW52`
- **Network:** Testnet
- **WASM Hash:** `7d71d0dc49889a2114c49f39a0687cd989b068105982cf1349c67c8ce3237c0d`
- **WASM Size:** 2178 bytes

## 📚 Teknik Detaylar

### Storage Yapısı

- **TASK_CNT:** Toplam görev sayacı (u32)
- **(TASK, task_id):** Her görev için Task struct'ı

### Task Struct

```rust
#[derive(Clone)]
#[contracttype]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub completed: bool,
}
```

## 🛠️ Geliştirme

### Yeni Özellik Ekleme

1. `contracts/hello-world/src/lib.rs` dosyasını düzenleyin
2. Yeni fonksiyonu `TodoContract` impl bloğuna ekleyin
3. Test ekleyin: `contracts/hello-world/src/test.rs`
4. Build edin: `stellar contract build`
5. Deploy edin: `stellar contract deploy`

## 📄 Lisans

Bu proje eğitim amaçlıdır.

## 🤝 Katkıda Bulunma

1. Fork yapın
2. Feature branch oluşturun (`git checkout -b feature/amazing-feature`)
3. Commit yapın (`git commit -m 'Add amazing feature'`)
4. Push yapın (`git push origin feature/amazing-feature`)
5. Pull Request açın

## 📞 İletişim

Sorularınız için issue açabilirsiniz.

---

**Not:** Bu contract testnet üzerinde deploy edilmiştir. Mainnet'e deploy etmeden önce kapsamlı testler yapın.
