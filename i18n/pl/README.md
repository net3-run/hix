# hio_api

Zintegrowany framework łączący obsługę HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamiczne cache'owanie certyfikatów i strumieniowe przetwarzanie partii, zbudowany na wątkowo-izolowanej asynchronicznej maszynie wykonawczej hio i kolumnowym kodekiem binarnym [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Wszystkie żądania RPC korzystają jednolicie z metody PUT; wejścia, wyjścia i błędy biznesowe są kodowane za pomocą icode. Pojedyncze żądanie obsługuje multipleksowane równoległe wywołania i strumieniowe wysyłanie z serwera, a przyrostowa lista wyliczeniowa oraz moduł wywołań po stronie przeglądarki są generowane automatycznie przez czysto konwencjonalne skanowanie bez makr.

## Cele projektowe

- Zintegrowany serwer
- Architektura bezblokowa lokalna dla wątku: Dziedziczy model pętli zdarzeń hio z wyłącznością na rdzeń; ścieżki krytyczne nie wprowadzają blokad międzyrdzeniowych, operacji atomowych ani opakowań wynikających z dynamicznego wywołania, a łańcuch oprogramowania pośredniczącego jest monomorfizowany w czasie kompilacji.
- Grupowe przetwarzanie wsadowe i multipleksowany strumień: Obsługuje montowanie niezależnego oprogramowania pośredniczącego w trasach. Współbieżne wywołania tej samej trasy są pakowane w jedno żądanie PUT; serwer wykonuje je współbieżnie i zwraca wyniki w kolejności zakończenia przez jawne strumieniowanie z ogranicznikami ramek, a także obsługuje ciągłe wypychanie danych po stronie serwera dla pojedynczego wywołania.
- Mechanizm bariery zapisu nagłówka: Generator kodu skanuje w czasie kompilacji sygnatury interfejsów pod kątem SetCookie lub SetHeader i generuje RpcHandler::writes_head. Serwer odkłada wysłanie nagłówków odpowiedzi do zakończenia wszystkich wywołań zapisu nagłówka, a następnie scala nagłówki i wznawia strumieniowe wyjście.
- Jednordzeniowa bezblokowa dynamiczna pamięć podręczna certyfikatów: Ładuje na żądanie według SNI i koalescuje współbieżne żądania, obsługuje współdzielenie certyfikatów z symbolami wieloznacznymi oraz wywołania zwrotne wygaśnięcia. Ta sama instancja pamięci podręcznej emituje odpowiednio konfiguracje serwera TCP i QUIC na podstawie ALPN.
- Generowanie kodu oparte wyłącznie na konwencji, bez makr: Wykorzystuje parsowanie składni Rust do skanowania katalogu konwencji i publicznych funkcji async, przyrostowo utrzymując wyliczenie funkcji z identyfikatorami nigdy nieużywanymi ponownie oraz dyspozytor, i generuje na żądanie moduły JS podlegające tree-shakingowi oraz pełne deklaracje typów zgodne z [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Bezproblemowe automatyczne grupowanie zadań i ponawianie CAPTCHA: środowisko uruchomieniowe przeglądarki automatycznie grupuje mikro-zadania według trasy; wywołania strumieniowe po stronie serwera są wysyłane niezależnie i obsługują anulowanie. Gdy wystąpi kod statusu CAPTCHA, wyskakujące okna nie są łączone — każde wywołanie jest ponawiane indywidualnie, a dane uwierzytelniające są zwracane w nagłówkach żądania.
- Restart bez przerw i łagodne wygaszanie: zintegrowano sygnał ShutdownFlag do stopniowego wygaszania oraz zapewniono przepływ gorącego restartu bez utraty pakietów w systemie Linux, w koordynacji z systemd, obejmujący migrację TCP i routing QUIC na poziomie jądra oparty na kodowaniu DCID.

## Układ modułów

To środowisko pracy zawiera wyłącznie pakiet RPC wyższego poziomu:

- core (hio_api_core): rdzeń strumieniowego przetwarzania wsadowego oparty na icode, definiujący jawne ramowanie odpowiedzi, kody statusu State, kontekst żądania Ctx i dostęp do właściwości, buforowanie ekstraktorów per partia, barię nagłówka zapisu RpcHandler::writes_head oraz StreamTx.
- cookie (hio_api_cookie): oprogramowanie pośredniczące dla plików cookie urządzenia i ekstraktor DeviceId; pojedyncze i Cookie zawiera identyfikator o stałej długości oraz datę wydania.
- captcha (hio_api_captcha): ekstraktor danych uwierzytelniających do ponawiania CAPTCHA, dekodujący nieuzupełniony base64url w nagłówku c.
- gen (hio_api_gen / hio-api-gen): narzędzie CLI do skanowania składni Rust i generowania kodu, które analizuje argumenty za pomocą clap_args i tworzy inkrementalnie stabilną wyliczenie Func, serwerowy mechanizm dystrybucji, moduły kodera-dekodera dla front-endu oraz deklaracje typów.
- js: środowisko uruchomieniowe po stronie przeglądarki _.js, zapewniające kolejkę wsadową opartą na mikro-zadaniach z automatycznym łączeniem, parsowanie ramek strumieniowych, niezależne ponawianie CAPTCHA oraz hooki dla kodów statusu.

## Ergonomia backendu

### Definicja interfejsu oparta wyłącznie na konwencjach, bez makr

Zgodnie z konwencjami katalogowymi [hpc](https://github.com/i18n-site/hpc), publiczne podmoduły w katalogu głównym są skanowane i odpowiadają grupom tras; publiczne funkcje async w podmodule są bezpośrednio udostępniane jako interfejsy, bez konieczności stosowania adnotacji makr proceduralnych w funkcjach biznesowych.

Przykładowo, mapowanie katalogów wygląda następująco:

- pub mod pub_api w api/mod.rs jest udostępniane jako moduł routingowy gen::pub_api
- pub async fn signin w api/auth.rs jest udostępniane jako interfejs w ramach tej grupy.

Parametry są automatycznie klasyfikowane według typu podczas analizy składni:

- Podstawowe elementy frameworka i uchwyty, w tym &Ctx, SetCookie, SetHeader oraz StreamTx, nie są uwzględniane na liście parametrów front-endu.
- Ekstraktory są jednolicie deklarowane za pomocą Ext, np. Ext(user): Ext<AuthUser>; typy biznesowe używają pełnych ścieżek, np. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, automatycznie pobierane przez kontekst po stronie serwera.
- Wszystkie pozostałe parametry są mapowane na argumenty wywołania po stronie front-endu w kolejności deklaracji, a cała zawartość żądania jest przesyłana jako icode.

Przykład funkcji biznesowej:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Wywołanie unarne: pomiń drugi parametr generyczny, gdy nie jest potrzebny niestandardowy typ błędu.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Niestandardowe ekstraktory i silnie typowane błędy biznesowe.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Interfejs write-head: oznaczony jako true w wygenerowanym writes_head, gdy sygnatura zawiera SetCookie lub SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Zwraca kod statusu CAPTCHA z opcjonalną zawartością wyzwania.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Błędy biznesowe są automatycznie konwertowane na silnie typowane ramki błędów za pomocą ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Strumieniowe wysyłanie po stronie serwera: ciągłe emitowanie wpisów za pomocą StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Gdy klient się rozłączy, send zwraca błąd; natychmiast zakończ działanie i zwolnij zadanie po stronie upstream.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktory i buforowanie wewnątrz partii

Jednoczesne wywołania w tej samej partii współdzielą kontekst żądania Ctx. Gdy niestandardowy ekstraktor implementuje Extract, jest buforowany według TypeId w kontekście wątkowym w ramach tej partii, co zapobiega redundantnemu odpytywaniu stanu logowania lub bazy danych przez wiele jednoczesnych podwywołań.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Bezpośrednio przerwij bieżące podwywołanie, zwracając kod statusu frameworka.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bariery nagłówków i współbieżne wykonanie

Nagłówki odpowiedzi HTTP muszą zostać wysłane przed pierwszym fragmentem treści; w przeciwnym razie serwer nie może już emitować Set-Cookie.

Generator kodu tworzy RpcHandler::writes_head(&self, func_id: u32) -> bool na podstawie sygnatur funkcji biznesowych; serwer przełącza tryb wyjścia w zależności od tego, czy partia zawiera wywołania write-head:

- W przypadku normalnej partii bez interfejsów write-head najbardziej zewnętrzne middleware natychmiast wyczyszcza nagłówki odpowiedzi HTTP po ich zapisaniu; podwywołania wykonują się współbieżnie i zwracają ramki w kolejności zakończenia.
- Gdy partia zawiera interfejsy write-head, wszystkie podwywołania nadal są uruchamiane współbieżnie, ale wyczyszczenie nagłówków odpowiedzi HTTP jest odroczone do momentu zakończenia wszystkich wywołań write-head; ramki z wcześniej zakończonych normalnych wywołań są buforowane w pamięci. Gdy ostatnie wywołanie write-head zakończy się lub zostanie przedwcześnie przerwane, nagłówki odpowiedzi są łączone i natychmiast wysyłane, bufor jest opróżniany, a bezpośrednie wyjście strumieniowe jest wznowione.

### Routing, middleware i uruchamianie

Routing wykorzystuje generyczny montaż oparty na łańcuchu, obsługując współistnienie zwykłych tras HTTP oraz grupowanych tras przetwarzania wsadowego; wszystkie trasy i middleware są monomorfizowane w czasie kompilacji, bez narzutu związanego z dyspatchem dynamicznym. Warstwy owijają od wewnętrznej do zewnętrznej zgodnie z kolejnością rejestracji; warstwy zarejestrowane później znajdują się po zewnętrznej stronie i otrzymują żądania jako pierwsze.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grupa publiczna: zamontowanie middleware Cookie identyfikatora urządzenia
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grupa uwierzytelniająca: opcjonalne dołączenie niezależnego middleware przed połączeniem z główną trasą
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Zwykła trasa HTTP.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Wspólne middleware zewnętrzne.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Pliki cookie urządzeń z innych domen wymagają jawnego włączenia poświadczeń
        .with_credential(true)
        // Nagłówek ponownej próby captcha wymaga jawnego dodania do listy dozwolonych
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

Podstawowa klasa hio_srv::Server udostępnia jawne punkty wejścia sterownika: Server::on(core, addr) oraz Server::with_listener(listener); po włączeniu funkcjonalności h3 metody with_alt_svc i serve_h3(app, h3_cfg) umożliwiają jednoczesną obsługę HTTP/1.1, HTTP/2 i HTTP/3 na tym samym porcie, przy wspólnym routingu, mechanizmach pośredniczących oraz flagu zamykania.

### Mechanizmy pośredniczące i narzędzia do obsługi żądań

Wyodrębniono z [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) oraz [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) do postaci mechanizmów pośredniczących i ekstraktorów wątkowych. Pliki cookie urządzeń zapewnia `hio_api_cookie`, uniwersalne mechanizmy pośredniczące HTTP — `hio_srv_mw`, a poświadczenia captcha — `hio_api_captcha`:

- CookieI: wykorzystuje pojedynczy plik cookie „i", którego wartość to szesnastobajtowy identyfikator urządzenia oraz stała czteroznakowa data wystawienia; w przypadku braku lub nieprawidłowego formatu generowane są losowe bajty, przesyłane w kodowaniu base64url z atrybutami HttpOnly, Secure, Path=/, Partitioned oraz maksymalnym okresem ważności czterystu dni.
- Automatyczne odnawianie: gdy data wystawienia przekracza domyślny interwał odnawiania (~12 dni) lub jest datą przyszłą, ten sam plik cookie „i" jest wystawiany ponownie z zaktualizowaną datą wystawienia; dla żądań w ramach tego interwału nie jest zapisywany żaden nagłówek odpowiedzi. Proxy brzegowe wykorzystują pierwsze 22 znaki jako stabilny klucz routingu.
- Polityka domeny: domyślnie stosowana jest CookieDomain::AUTO_TLD, która wyodrębnia końcową etykietę publicznego sufiksu z nagłówka Host żądania (można ją dostosować za pomocą with_tld_level); obsługiwane są również CookieDomain::fixed dla z góry określonej domeny oraz CookieDomain::HOST_ONLY ograniczająca zakres do bieżącego Host.
- RealIp: domyślnie nagłówki proxy nie są zaufane; po wywołaniu .trusted() rzeczywisty adres klienta jest ustalany w kolejności priorytetów: CF-Connecting-IP, X-Real-IP, X-Forwarded-For, a w przypadku braku pasującego nagłówka lub braku włączenia zaufania — jako adres połączenia z peerem.
- CaptchaToken: odczytuje poświadczenie captcha w kodowaniu base64url z nagłówka ponownej próby „c" i wstrzykuje je do kontekstu w celu weryfikacji przez API.
- Cors: obsługuje CorsOrigin::Any, CorsOrigin::Echo oraz CorsOrigin::Fixed; automatycznie przechwytuje żądania preflight OPTIONS i zwraca 204; domyślnie dozwolony jest tylko content-type, a nagłówek captcha jest dołączany za pomocą allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: weryfikuje limit długości żądania w bajtach na etapie middleware i zwraca 413 Payload Too Large w przypadku przekroczenia.
- TraceLog: gdy odpowiedni cel logowania Info jest włączony, rejestruje metodę, ścieżkę, kod statusu, adres peer oraz czas trwania w mikrosekundach dla każdego żądania.

## Protokół Wire i kody statusu

### Ramkowanie żądań i odpowiedzi

Metoda żądania jest ustalona na PUT; ciało stanowi pojedynczy wywołanie zakodowane w icode:

- id_li: lista numerów sekwencyjnych wywołań; numery sekwencyjne są unikalne w ramach tej samej partii.
- func_li: lista ordinali funkcji w postaci wyliczenia
- arg_li: lista zakodowanych w icode bajtowych ładunków dla odpowiednich argumentów

Odpowiedź zwraca HTTP 200, wykorzystując jawne ramkowanie oparte na długości w ramach HTTP/1.1 Transfer-Encoding: chunked lub strumienia DATA w HTTP/2 i HTTP/3; parsowanie jest niezależne od granic segmentacji warstwy transportowej:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

W ramach tej samej partii różne call_id są zapisywane z powrotem w faktycznej kolejności zakończenia; punkt końcowy strumieniowania po stronie serwera emituje wiele kolejnych ramek StreamItem dla tego samego call_id, a następnie ramkę StreamEnd lub błąd. Gdy call_id wynosi 0, oznacza to błąd ramkowania na poziomie partii, taki jak niepowodzenie dekodowania, przepełnienie licznika lub przekroczenie limitu rozmiaru.

### Definicje kodów statusu

Podstawowa reprezentacja wykorzystuje u8 dla statusu pojedynczego wywołania; framework rezerwuje następującą semantykę:

- Ok: Wywołanie unarne zakończyło się powodzeniem; ładunek to bajty icode wartości zwracanej
- StreamItem: pojedynczy element danych strumieniowych; ładunek to bajty icode typu elementu
- StreamEnd: strumieniowanie zakończyło się normalnie; ładunek jest pusty
- Err: zwrócono błąd warstwy biznesowej; ładunek to bajty icode typu błędu punktu końcowego
- Captcha: wymagana weryfikacja, że użytkownik jest człowiekiem; ładunek to opcjonalne dane wyzwania captcha
- NeedSignin: brak zalogowania lub wygasła sesja
- NoPermission: niewystarczające uprawnienia
- RateLimit: uruchomiono ograniczenie liczby żądań
- MissFunc: ordinal funkcji nie znaleziono lub został wycofany
- ArgsInvalid: niepowodzenie dekodowania ciała żądania, argumentów wejściowych lub nagłówka żądania captcha.
- BatchLimit: liczba wywołań lub rozmiar ładunku na partię przekroczyły limit
- Internal: nieoczekiwany błąd wewnętrzny serwera
- MiddlewareErr: middleware odrzuciło lub nie wykonało żądania

### Mechanizm ponawiania Captcha

Gdy wiele jednoczesnych podwywołań jednocześnie wyzwala Captcha, frontend nie łączy żądań Captcha; zamiast tego niezależnie wywołuje zarejestrowaną przez użytkownika asynchroniczną funkcję Captcha dla każdego call_id, a następnie ponownie wysyła pojedyncze żądanie PUT z poświadczeniem w formacie base64url w nagłówku żądania HTTP `c` bezpośrednio do serwera.

## Generowanie kodu i inkrementalna ewolucja

### Skanowanie i argumenty CLI

Narzędzie CLI analizuje argumenty za pomocą clap_args i skanuje publiczne moduły oraz funkcje w określonym katalogu źródłowym:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argument pozycyjny: ścieżka do katalogu źródłowego API w Rust (zawierającego mod.rs lub lib.rs).
- --rs: katalog wyjściowy dla generowanych wyliczeń Rust, powiązań tras oraz dyspozytora
- --js: katalog wyjściowy dla generowanych koderów frontendowych, funkcji punktów końcowych oraz deklaracji typów
- --runtime: ścieżka importu środowiska uruchomieniowego frontendu w generowanym kodzie; domyślnie ./_.js
- --icode-pkg: nazwa pakietu importu dla podstawowego środowiska uruchomieniowego icode w generowanym kodzie; domyślnie @i18n.site/icode.
- --bigint-type: mapuje określony alias typu na koder BigInt (u64n lub i64n); obsługuje wartości oddzielone przecinkami lub wielokrotne flagi.

### Inkrementalnie stabilne wyliczenia i generowanie struktur argumentów

Każde skanowanie najpierw odczytuje istniejące wygenerowane pliki i dostosowuje numerację na podstawie pełnej nazwy funkcji; nowe funkcje otrzymują kolejny numer sekwencyjny, usunięte funkcje zachowują swój numer jako placeholder w komentarzu, który nigdy nie jest ponownie używany, a przywrócona funkcja o tej samej nazwie nadal używa swojego oryginalnego numeru, zapewniając kompatybilność protokołu między wersjami podczas wdrożeń szarych i gorących restartów:

```rust
// NIE EDYTUJ, WYGENEROWANO PRZEZ hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Dla argumentów funkcji biznesowych (z wyłączeniem parametrów frameworka) automatycznie stosują się następujące zasady:

- Brak argumentów biznesowych: wyślij bezpośrednio pustą zawartość; nie generuje się żadnej struktury.
- Pojedynczy argument biznesowy, który jest już niestandardową strukturą: użyj bezpośrednio tej struktury.
- Pojedyncze parametry wejściowe typu skalarnego, kontenera lub wyliczenia, a także funkcje z wieloma parametrami, automatycznie syntetyzują ukrytą strukturę wejściową w wygenerowanym pliku w celu przeniesienia końcowych adnotacji metadanych icode, co ułatwia późniejsze dodawanie opcjonalnych parametrów na końcu bez naruszania kompatybilności ze starymi klientami.
- Jeśli funkcja biznesowa przyjmuje argumenty w postaci &str lub &[u8], wygenerowana struktura argumentów automatycznie zawiera parametry czasu życia i wykonuje zapożyczenie z bufora żądania z dekodowaniem bez kopiowania; końcowe, kolejne parametry typu Option są automatycznie oznaczane markerami wartości domyślnych icode.

### Śledzenie i walidacja osiągalności typów

Skaner rozpoczyna pracę od korzennych typów interfejsu eksponowanych przez każdą trasę i śledzi w dół przez argumenty, wartości zwracane, elementy StreamTx oraz błędy biznesowe, aby monitorować niestandardowe struktury, enumy i aliasy typów referencjonowane między modułami i w całym workspace:

- Generowane są wyłącznie typy faktycznie osiągalne z interfejsu; wewnętrzne prywatne struktury danych nie są eksponowane na front-endzie.
- Struktury generyczne są monomorfizowane dla argumentów typów interfejsu; aliasy typów są przezroczyście rozstrzygane.
- Atrybuty pomijania i wartości domyślnych const na poziomie pól są zsynchronizowane; jeśli wartość domyślna zawiera złożone wyrażenie, które nie może zostać wyliczone po stronie statycznej, zgłaszany jest błąd w czasie skanowania.
- Dla typów całkowitych wymagających pełnej precyzji sześćdziesięciobitowej opcja --bigint-type mapuje wskazany alias na kodek BigInt, aby uniknąć utraty precyzji spowodowanej liczbami zmiennoprzecinkowymi podwójnej precyzji w przeglądarce.
- Jeśli osiągalny niestandardowy typ nie posiada derive icode Encode lub Decode, faza skanowania zgłasza błąd wraz z dokładną ścieżką do pliku.

### Struktura artefaktu JS i przepuszczanie komentarzy

Zgodnie ze stylem statycznej kompilacji [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), generowanie kodu front-endowego jest zrealizowane w czystym Rust bez zależności od hostowego środowiska uruchomieniowego Node lub Bun:

- Struktury i krotki zachowują swoją kompaktową reprezentację jako tablice pozycyjne; w czasie kompilacji powtarzające się natywne kombinatory są wyciągane do wspólnych _e.js i _d.js; typy o identycznej sygnaturze serializacji są automatycznie ponownie eksportowane do ponownego użycia, co umożliwia bundlerowi tree-shaking na żądanie.
- Dla każdej struktury synchronicznie generowany jest obiekt stałych indeksów pól, obsługujący zarówno destrukcję tablicy, jak i dostęp do pól po nazwie za pośrednictwem stałych indeksów, z zerowym narzutem owijania obiektowego.
- Enumy bez ładunku generują nazwane obiekty stałych całkowitych; enumy z ładunkiem generują rozróżnione unie krotek; enumy i struktury błędów biznesowych są automatycznie wiązane z dekodorem błędów odpowiadającego wywołania.
- Każdy plik interfejsu importuje podstawowe prymitywy wywołania z ./_.js, automatycznie wiążąc identyfikator funkcji, enkoder wejściowy, dekoderek wyjściowy i dekoderek błędów.
- Generuje również synchronicznie kompletne pliki deklaracji .d.ts, korzystając z nazwanych krotek TypeScript w celu zachowania wszystkich nazw pól, typów stałych indeksów pól oraz definicji wariantów wyliczeń.
- Wyciąga komentarze dokumentacyjne ze źródła Rusta i automatycznie przenosi je do funkcji, parametrów, struktur, pól oraz wariantów wyliczeń w generowanych plikach .js i .d.ts.

## Ergonomia frontendu

### Konfiguracja runtime

Frontendowy runtime ./_.js eksportuje State, StatusError oraz następujące hooki konfiguracji środowiska:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Ustaw adres bazowy API lub prefiks trasy
setBase('/api')

// Opcjonalnie: dostosuj limit partii (domyślnie: do 64 elementów i 256 KiB na partię).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Zarejestruj asynchroniczną logikę okna popup CAPTCHA; każde wywołanie uruchamia ją osobno, bez scalania
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Zarejestruj globalny hook kodu statusu; zwracana wartość może służyć do odsubskrybowania.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Wywołania biznesowe i automatyczne grupowanie w partie

Generowane funkcje frontendowe działają identycznie jak zwykłe funkcje asynchroniczne; runtime utrzymuje kolejkę oczekujących żądań dla każdej trasy i obsługuje przekazywanie sygnału oraz nagłówków za pośrednictwem opcjonalnego parametru końcowego:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Wywołania do tej samej trasy w tej samej pętli zdarzeń są automatycznie scalane w jedno żądanie PUT za pomocą mikrozadań
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Pola są dostępne za pomocą dekompozycji lub stałych indeksów struktur, bez dodatkowych obiektów opakowujących
const [uid, name] = user
console.log(uid, name, user[User.name])

// Silnie typowane błędy biznesowe są automatycznie dekodowane, a następnie rzucane
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Serwerowe strumieniowe odesłania zwracają AsyncIterable i obsługują aktywne anulowanie za pomocą AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Reguły grupowania w partie i bezpośredniego wysyłania:

- Pojedyncze wywołania do tej samej trasy są umieszczane w kolejce, a mikrozadanie jest planowane przy pierwszym elemencie w celu zbiorczego opróżnienia kolejki; gdy liczba elementów w kolejce lub liczba zakodowanych bajtów osiągnie limit, partia jest wysyłana natychmiast.
- Wywołania ponawiające z nagłówkiem captcha c, zbyt duże ładunki przekraczające próg bajtów dla pojedynczej partii oraz wywołania ze strumieniowaniem po stronie serwera automatycznie omijają kolejkę partii i wysyłają niezależne żądania PUT, co zapobiega przypadkowemu przerwaniu krótkich wywołań w tej samej partii wskutek anulowania żądania strumieniowego przez frontend.

## Dynamiczna pamięć podręczna certyfikatów

Dla scenariuszy TLS i QUIC obejmujących wiele domen zapewnia umowę do ładowania certyfikatów oraz bezblokadową pamięć podręczną dla pojedynczego rdzenia:

- Odseparowana adaptacja pamięci: hio_cert_trait::CertLoader nie wymaga ograniczenia Send, dzięki czemu warstwa bazowa może bezpośrednio trzymać pulę połączeń lokalną dla wątku; metoda load przyjmuje opcjonalne SNI (zwraca CertScope::Default, gdy SNI jest nieobecne) i obsługuje zakresy Exact oraz Wildcard.
- Jednoczesne łączenie i usuwanie: hio_cert::CertStore jest współdzielony za pomocą Rc per rdzeń; jednoczesne zimne ładowania dla tej samej domeny są łączone w jedno żądanie do źródła z kontrolą czasu oczekiwania; obsługuje polityki usuwania S3-FIFO i LRU, ujemne buforowanie dla pustych wyników i błędów oraz okresowe czyszczenie w tle.
- Bezpieczne usuwanie przy wygaśnięciu: po wykryciu wygasłego certyfikatu do CertLoader::remove przekazywany jest obiekt ExpiredCert zawierający odcisk SHA-256 certyfikatu liściowego, co zapobiega przypadkowemu usunięciu nowo wydanego certyfikatu podczas jednoczesnego odnawiania.
- Ponowne użycie między protokołami: ten sam obiekt CertStore generuje i buforuje konfiguracje serwerowe dla TCP i QUIC za pomocą resolve_tcp i resolve_quic zgodnie z skonfigurowanymi listami ALPN oraz implementuje interfejs SniResolve w celu bezpośredniej integracji z procesem uzgadniania TLS.

## Gracjalne wyłączanie i restarty bez zakłóceń

### Sygnały wyłączenia i zamykanie połączeń

Serwer monitoruje sygnały przerwania i zakończenia za pomocą hio_signal::ShutdownFlag (Server::with_shutdown_flag lub fasada Server::with_ctrl_c):

- Po otrzymaniu sygnału natychmiast wstrzymuje przyjmowanie nowych połączeń, budzi i zamyka bezczynne, długotrwałe połączenia; równocześnie wysyła ramki GOAWAY do aktywnych połączeń HTTP/2 i HTTP/3, informując klientów o migracji.
- Czeka, aż bieżące żądania i aktywne strumienie zakończą się naturalnie w ramach okna drain_timeout, a następnie gracjalnie zwalnia pozostałe połączenia i kończy proces po przekroczeniu czasu oczekiwania.

### Hot restart na Linuxie i integracja z systemd

Dla architektury Linux z niezależnymi pętlami zdarzeń per rdzeń, moduły hio_restart i hio_quic_dcid współdziałają w celu osiągnięcia hot restartu bez utraty pakietów:

- Podział ruchu i migracja TCP na poziomie jądra: każdy rdzeń roboczy nasłuchuje na porcie za pomocą SO_REUSEPORT; w systemie Linux KernelRouter tworzy współdzieloną mapę i dołącza BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Gdy nowa instancja jest gotowa, generacja active_gen jest przełączana, aby przekierować nowe połączenia do nowego procesu, a net.ipv4.tcp_migrate_req migruje połączenia w trakcie uzgadniania, które nie zostały jeszcze pobrane przez accept.
- Routing QUIC oparty na DCID: serwer QUIC koduje magiczną wersję, numer generacji oraz identyfikator rdzenia roboczego w identyfikatorze docelowego połączenia DcidRoute. W oknie aktualizacji program eBPF kieruje pakiety uzgadniania z długim nagłówkiem do nowej generacji, a pakiety danych z krótkim nagłówkiem zawierające starą generację zwraca do odpowiedniego rdzenia starego procesu, który współpracuje, wysyłając HTTP/3 GOAWAY w celu ukierunkowania migracji klienta.
- Przepływ koordynacji systemd: jednostka usługi wykorzystuje tryb Type=notify; SdNotify zgłasza do systemd stany Ready, Reloading i Stopping oraz przekazuje deskryptor pliku mapy BPF za pomocą gniazda domeny Unix, zanim powiadomi starą instancję o wygaszaniu.
- Maszyna deweloperska i tryb awaryjny w ograniczonym środowisku: w systemie macOS lub w środowiskach pozbawionych uprawnień CAP_BPF / CAP_NET_ADMIN system automatycznie przechodzi na przekazywanie deskryptora pliku nasłuchującego za pomocą gniazda domeny Unix SCM_RIGHTS (handoff_listener) i kończy wygaszanie połączeń w połączeniu z GOAWAY.

## Budowanie tego obszaru roboczego

Krate zależą od środowiska uruchomieniowego poprzez wymaganie `path` obok rejestrowego `version`, dlatego kopia [hio](https://atomgit.com/net3/hio) musi znajdować się obok tego repozytorium. `cargo publish` usuwa ścieżkę i zachowuje wymaganie wersji, więc lokalna struktura nie wpływa na wydanie.
