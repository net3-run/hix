# hio_api_core

Zbudowany w oparciu o jednojądrowe środowisko uruchomieniowe hio oraz rdzeń strumieniowych partii RPC z [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), na bazie [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Pojedyńcze żądanie PUT zawiera partię wywołań zakodowanych w formacie icode. Serwer równolegle wykonuje wszystkie podwywołania na rdzeniu, który przyjął połączenie, i zapisuje wyniki do strumienia odpowiedzi z jawnymi ramkami, w kolejności ukończenia; poszczególne wywołania mogą również nieprzerwanie przesyłać dane. Gdy partia zawiera wywołania zapisujące nagłówki odpowiedzi, nagłówki są trzymane do zakończenia ostatniego wywołania zapisującego nagłówki, a następnie wysyłane łącznie.

## Kluczowe funkcje

- Ciało żądania to `CallLi`; równoległe listy dostarczają odpowiednio numer sekwencyjny wywołania, identyfikator funkcji oraz argumenty wejściowe zakodowane w formacie icode; podczas dekodowania weryfikuje się zgodność ich długości, niezerowość i unikalność numerów sekwencyjnych wywołań oraz respektowanie limitu liczby wywołań w partii i limitu bajtów; ciało żądania przekraczające limit jest odrzucane przed alokacją pamięci podczas dekodowania kolumnowego.
- Strumień odpowiedzi wykorzystuje jawne ramkowanie w obrębie fragmentowanego ciała HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; numery sekwencyjne wywołań zaczynają się od 1, a 0 jest zarezerwowane dla błędów protokołu na poziomie partii; parsowanie nie zależy od granic pakietów na warstwie transportowej; liczby całkowite o zmiennej długości wykorzystują zwartą reprezentację LEB128, a nieminimalne kodowania, które przekraczają szerokość liczby całkowitej lub zawierają zbędne bajty, są odrzucane jako błędy protokołu.
- Parsowanie ramek wykorzystuje bezpośrednio bufor odpowiedzi bez kopiowania ładunków, co umożliwia wywołującym odczytywanie ramek w kolejności napływu. W przypadku niepowodzenia dekodowania kursor wywołującego nie jest przesuwany.
- Kody statusu obejmują: sukces, wejście do strumienia, koniec strumienia, błąd biznesowy, kod weryfikacyjny, brak uwierzytelnienia, brak autoryzacji, ograniczenie tempa, brak funkcji, nieprawidłowe dane wejściowe, przekroczenie limitu partii, błąd wewnętrzny oraz błąd oprogramowania pośredniczącego.
- Model błędów rozróżnia statusy frameworka od silnie typowanych błędów biznesowych. Błędy biznesowe można automatycznie konwertować za pomocą `?`; kody statusu można zwracać samodzielnie lub z zakodowanym ładunkiem. Status zwracany przez ekstraktory można również przekonwertować na dowolny typ błędu biznesowego.
- Równoległe podwywołania w tej samej partii współdzielą kontekst żądania. Własne ekstraktory są buforowane według typu: gdy wiele podwywołań jednocześnie pobiera ten sam typ, `from_ctx` jest uruchamiane tylko raz, a pozostałe czekają na ponowne użycie wyniku. Niepowodzenia są również współdzielone; jeśli zadanie ekstrakcji zostanie anulowane, oczekujące wątki otrzymają błąd, zamiast wieszać się bezterminowo.
- Metoda `Ctx::attr` udostępnia atrybuty żądania zamontowane przez middleware, dzięki czemu zewnętrzne implementacje `Extract` mogą je odczytywać, bez konieczności informowania jądra o jakichkolwiek polach biznesowych. Ciasteczka urządzenia, kody weryfikacyjne oraz zaufane adresy IP klientów są dostarczane odpowiednio przez [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) i [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Bariera zapisu nagłówków jest oznaczana w czasie kompilacji na podstawie sygnatury: jeśli partia nie zawiera wywołań zapisujących nagłówki, nagłówki odpowiedzi są wysyłane natychmiast. Jeśli je zawiera, wszystkie podwywołania są najpierw wykonywane równolegle, ramki wyników ze zwykłych wywołań są wstrzymywane, a gdy ostatnie wywołanie zapisujące nagłówki zakończy działanie, nagłówki są łączone i wysyłane jednorazowo. Bariera jest rozstrzygana w momencie `Drop` nadawcy wywołania, dlatego nagłówki są nadal wysyłane, nawet gdy wywołanie zapisujące nagłówki zakończy się paniką lub zostanie anulowane.
- Wywołanie jest zamykane po ramce zakończenia; kolejne duplikatne wysyłki są ignorowane.
- Interfejs strumieniowy po stronie serwera nieprzerwanie wysyła wpisy za pomocą `StreamTx`; gdy rozłączenie klienta zamyka kanał bazowy, operacja wysyłania natychmiast zwraca błąd, co pozwala zadaniu biznesowemu na zakończenie.
- Cały stan wykorzystuje `Rc`, `Cell` i `RefCell`; nie wprowadzono żadnych blokad międzyrdzeniowych, operacji atomowych ani skrzynkowanych futures.

## Użycie

Poniższy przykład odpowiada plikowi `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstruje dyspozytor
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

// Wyodrębnia zalogowanego użytkownika raz na partię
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

// Demonstruje błędy biznesowe
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funkcja biznesowa: `?` propaguje status ekstraktora do `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Zwraca parametr UTF-8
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

`Extract::from_ctx` zwraca `Result` z tej biblioteki; `Ctx::extract` zwraca `StatusErr`. Obie konwersje pozwalają funkcji biznesowej używać `?` do bezpośredniego propagowania błędów, niezależnie od tego, czy zwraca `Result<T>`, czy `Result<T, BizErr>`.

## Interfejsy

- `RpcHandler`: `writes_head` i `call`; generowany kod implementuje dystrybucję dla każdej grupy funkcji.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementuje `Handler` i może być zamontowane bezpośrednio na `Router::put` z dodatkowymi warstwami middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: umowa dla niestandardowych ekstraktorów oraz typ opakowujący dla funkcji biznesowych.
- `SetHeader`: dodaje nagłówki odpowiedzi i nadpisuje kod statusu. `SetCookie`: dodaje ciasteczko.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, który wysyła ramkę `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kody statusu, nośniki błędów, status ekstraktora oraz aliasy wyników.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` oraz `decode_frame_li`: kodowanie/dekodowanie ramek odpowiedzi, gdzie `FrameRef` pożycza bufor źródłowy bez kopiowania.
- `CallLi` i `RpcCfg`: partia żądań z limitami liczby wywołań, długości i rozmiaru surowego ciała żądania.
