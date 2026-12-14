# hio_api_core

Rdzeń RPC do strumieniowego przetwarzania wsadowego, oparty na jednordzeniowym czasie uruchomienia hio i [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), zbudowany na [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Pojedyncze żądanie PUT przenosi partię wywołań zakodowanych w icode. Serwer wykonuje równolegle wszystkie podwywołania na rdzeniu, który przyjął połączenie, a wyniki zapisuje do jawnie kadrkowanego strumienia odpowiedzi w kolejności ukończenia; pojedyncze wywołanie może również stale przesyłać dane. Gdy partia zawiera wywołania zapisujące nagłówek odpowiedzi, nagłówek jest wysyłany zbiorczo dopiero po zakończeniu ostatniego takiego wywołania.

## Główne cechy

- Treścią żądania jest `CallLi`; lista równoległa podaje kolejno numer wywołania, identyfikator funkcji oraz parametry wejściowe zakodowane w icode. Podczas dekodowania weryfikowane są: zgodność długości, fakt, że numery wywołań są niezerowe i unikalne, a także górne limity liczby elementów partii i rozmiaru w bajtach. Treść żądania przekraczająca te limity jest odrzucana jeszcze przed alokacją pamięci w dekodowaniu kolumnowym.
- Strumień odpowiedzi wewnątrz bloków HTTP używa jawnego kadrkowania `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; numery wywołań zaczynają się od 1, a 0 jest zarezerwowane dla błędów protokołu na poziomie partii. Parsowanie nie zależy od granic segmentów warstwy transportowej. Liczby o zmiennej długości są kodowane zwarto w LEB128 – kodowania przekraczające szerokość liczby całkowitej lub zawierające zbędne bajty są odrzucane jako błąd protokołu.
- Parsowanie ramek bezpośrednio pożycza bufor odpowiedzi bez kopiowania ładunku, dzięki czemu strona wywołująca może odczytywać ramki kolejno według ich przybycia. W przypadku błędu dekodowania wskaźnik strony wywołującej nie jest przesuwany.
- Kody stanu obejmują: sukces, element strumieniowy, koniec strumienia, błąd biznesowy, weryfikacja, brak logowania, brak uprawnień, limitowanie przepustowości, brak funkcji, błąd parametrów wejściowych, przekroczenie limitu partii, błąd wewnętrzny oraz błąd oprogramowania pośredniczącego.
- Model błędów rozróżnia stany frameworka od silnie typowanych błędów biznesowych. Błędy biznesowe można automatycznie konwertować za pomocą `?`; kody stanu można zwracać bezpośrednio lub wraz z zakodowanym ładunkiem, a stany zwracane przez ekstraktory również można konwertować na dowolny typ błędu biznesowego.
- Równoległe podwywołania w tej samej partii współdzielą kontekst żądania. Własne ekstraktory są buforowane według typu: gdy wiele podwywołań jednocześnie pobiera ten sam typ, `from_ctx` jest wykonywane tylko raz, a pozostałe czekają i ponownie wykorzystują wynik. Błąd również jest ponownie wykorzystywany; gdy zadanie ekstrakcji zostanie anulowane, czekające wątki otrzymują błąd, zamiast pozostawać zawieszone.
- `Ctx::attr` udostępnia atrybuty żądania zamontowane przez oprogramowanie pośredniczące; zewnętrzne implementacje `Extract` odczytują je na tej podstawie, a rdzeń nie musi znać żadnych pól biznesowych. Pliki cookie urządzenia, weryfikacja i zaufane adresy IP klientów znajdują się odpowiednio w [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) oraz [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Bariera zapisu nagłówka jest oznaczana sygnaturą na etapie kompilacji: jeśli partia nie zawiera wywołań zapisujących nagłówek, nagłówek odpowiedzi jest wysyłany natychmiast; jeśli tak – najpierw równolegle wykonuje się wszystkie podwywołania, ramki wyników zwykłych wywołań są tymczasowo buforowane, a po zakończeniu ostatniego wywołania zapisującego nagłówek nagłówki odpowiedzi są łączone i wysyłane jednorazowo. Bariera jest finalizowana przez `Drop` nadawcy wywołania, dzięki czemu nagłówek odpowiedzi zostanie wysłany nawet w przypadku panic lub anulowania takiego wywołania.
- Wywołanie jest zamykane po ramce kończącej; dalsze powtórzone wysyłania są ignorowane.
- Interfejs strumieniowy serwera umożliwia ciągłe wysyłanie elementów za pomocą `StreamTx`; gdy rozłączenie klienta powoduje zamknięcie kanału niższego poziomu, operacja wysyłania natychmiast zwraca błąd, a zadania biznesowe mogą zakończyć działanie.
- Wszystkie stany są obsługiwane za pomocą `Rc`, `Cell` i `RefCell`, bez wprowadzania blokad między rdzeniami, operacji atomowych ani opakowanych future.

## Użycie

Poniższy przykład odpowiada plikowi `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Przykład dystrybutora
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Dla każdej partii pobierany jest raz zalogowany użytkownik
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Przykład błędu biznesowego
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funkcja biznesowa: `?` przekazuje stan ekstraktora do `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Odwzorowuje jeden parametr UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` zwraca `Result` z crate'a, a `Ctx::extract` zwraca `StatusErr`; te dwie konwersje pozwalają funkcjom biznesowym – niezależnie od tego, czy zwracają `Result<T>`, czy `Result<T, BizErr>` – bezpośrednio przekazywać błędy za pomocą `?`.

## Interfejsy

- `RpcHandler`: `writes_head` i `call` – dystrybucja dla każdej grupy funkcji jest realizowana przez kod generowany.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementuje `Handler` i może być bezpośrednio podpięte pod `Router::put`, z możliwością dalszego dodawania warstw oprogramowania pośredniczącego.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: umowa dla własnych ekstraktorów oraz typy opakowujące dla funkcji biznesowych.
- `SetHeader`: dodaje nagłówki odpowiedzi i nadpisuje kod stanu. `SetCookie`: dodaje plik cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send` – wysyła ramki `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: aliasy dla kodów stanu, nośników błędów, stanów ekstraktorów i wyników.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` oraz `decode_frame_li`: kodowanie i dekodowanie ramek odpowiedzi; `FrameRef` pożycza źródłowy bufor bez kopiowania.
- `CallLi` i `RpcCfg`: partia żądań oraz limity liczby elementów, długości i rozmiaru oryginalnej treści żądania.
