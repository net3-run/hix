# hio_api_core

hio को एक-कोर रनटाइम र [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) को स्ट्रिमिङ ब्याच-प्रोसेसिङ RPC कोर्नमा आधारित, जुन [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) माथि निर्माण गरिएको छ।

एउटै PUT अनुरोधले icode-encoडेड कलहरूको एउटा ब्याच बोक्छ। सर्भरले कनेक्सन स्वीकार गर्ने कोरमा सबै उप-कलहरू समाङ्गिक रूपमा सञ्चालन गर्छ र पूर्णताको क्रममा नतिजाहरू स्पष्ट फ्रेम गरिएको प्रतिक्रिया स्ट्रिममा लेख्छ; एउटा कलले पनि निरन्तर डेटा धकेल्न सक्छ। ब्याचमा प्रतिक्रिया हेडर लेख्ने कलहरू समावेश हुँदा, प्रतिक्रिया हेडरहरू अन्तिम हेडर-लेखन कल सकिएसम्म प्रतीक्षा गरेर एकैपटक पठाइन्छ।

## मुख्य विशेषताहरू

- अनुरोध बडी `CallLi` हुन्छ, समाङ्गिक सूचीले कल क्रम-अङ्क, फन्सन नम्बर र icode-encoडेड इनपुट प्यारामिटरहरू दिन्छ; डिकोडिङ गर्दा लम्बाइ मेल खाने, कल क्रम-अङ्क 0 नभएको र दोहोरो नभएको, ब्याच संख्या र बाइट सीमा जाँच गरिन्छ; सीमा भन्दा बढी अनुरोध बडी कलम्भ-आधारित डिकोडिङले मेमोरी आवंटन गर्नुअघि नै अस्वीकार गरिन्छ।
- प्रतिक्रिया स्ट्रिमले HTTP चंक बडीमा स्पष्ट फ्रेमिङ `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` प्रयोग गर्छ; कल क्रम-अङ्क 1 बाट सुरु हुन्छ, 0 ब्याच-स्तर प्रोटोकल त्रुटिका लागि राखिएको छ; विश्लेषणले ट्रान्समिसन-स्तर प्याकेट-कटting सीमाहरूमा निर्भर गर्दैन; भेरिएबल-लेंथ अङ्कहरूले कम्प्याक्ट LEB128 प्रयोग गर्छ, अङ्क रुढी भन्दा बाहिर वा अपर्याप्त बाइटसहित न्यूनतम-न-encoडिङ सबै प्रोटोकल त्रुटि मानिने।
- फ्रेम विश्लेषणले प्रतिक्रिया बफर सिधै उधारी गर्छ, पेलोड नकल गर्दैन; कलरले आगमनको क्रममा फ्रेम-दर-फ्रेम पढ्न सक्छ; डिकोडिङ विफल हुँदा कलरको कर्सर सर्दैन।
- स्थिति कोडहरूले सफलता, स्ट्रिमिङ एन्ट्री, स्ट्रिम समापन, ब्याज त्रुटि, क्याप्चा कोड, प्रवेश नगरेको, अधिकार छैन, थ्रोटल, फन्सन नभएको, इनपुट त्रुटि, ब्याच सीमा-बिस्तार, आन्तरिक त्रुटि र मिडियेवर त्रुटि समेट्छ।
- त्रुटि मोडेलले फ्रेमवर्क स्थिति र स्ट्रङ-टाइप्ड ब्याज त्रुटि बीच फरक पार्छ; ब्याज त्रुटि `?` ले स्वतः रूपान्तरण गर्न सकिन्छ, स्थिति कोड न्युड रिटर्न गर्न सकिन्छ वा encoडेड पेलोडसहित फिर्ता गरिन्छ; एक्सट्र्याक्टरले फिर्ता गर्ने स्थिति पनि कुनै पनि ब्याज त्रुटि प्रकारमा रूपान्तरण गर्न सकिन्छ।
- एउटै ब्याचका समाङ्गिक उप-कलहरूले अनुरोध कट्चक्स साझा गर्छन्। कस्टम एक्सट्र्याक्टरहरू प्रकारअनुसार केस गरिन्छन्; धेरै उप-कलहरूले एकैपटक एउटै प्रकार एक्स्ट्र्याक्ट गर्दा `from_ctx` एकपटक मात्र सञ्चालन हुन्छ, बाँकीले प्रतीक्षा गरेर नतिजा पुनः प्रयोग गर्छन्; असफलता पनि पुनः प्रयोग हुन्छ, एक्स्ट्र्याक्सन कार्य रद्द हुँदा प्रतीक्षाकर्ताहरूले त्रुटि पाउँछन्, अनन्तसम्म लटकदैनन्।
- `Ctx::attr` ले मिडियेवरले राखेका अनुरोध गुणहरू प्रकट गर्छ, बाह्यी `Extract` कार्यान्वयनले यसको आधारमा गुणहरू पढ्छ, कोर्नले कुनै पनि ब्याज फिल्ड चिन्नुपर्दैन। डिभाइस कुकी, क्याप्चा कोड र विश्वसनीय क्लाइन्ट IP क्रमशः [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) र [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) मा छन्।
- हेडर-लेखन ब्यारियर कम्पाइल-समय सिग्नेचुर मार्क गरिन्छ: ब्याचमा हेडर-लेखन कल नभएको अवस्थामा प्रतिक्रिया हेडर तुरुन्तै पठाइन्छ; हेडर-लेखन कल समावेश हुँदा पहिले सबै उप-कलहरू समाङ्गिक रूपमा सञ्चालन गरिन्छ, सामान्य कलहरूको नतिजा फ्रेमहरू अस्थायी रूपमा राखिन्छ, अन्तिम हेडर-लेखन कल सकिएमा प्रतिक्रिया हेडरहरू मर्ज गरेर एकैपटक पठाइन्छ। ब्यारियर कल सेन्डरको `Drop` ले समाधान गर्छ, हेडर-लेखन कल panic हुन्छ वा रद्द हुन्छ भने पनि प्रतिक्रिया हेडरहरू पठाउन सकिन्छ।
- कल समापन फ्रेम पछि बन्द हुन्छ, पछिका दोहोरो पठाउनेहरूलाई बेवास्ता गरिन्छ।
- सर्भर पक्षको स्ट्रिमिङ इन्टरफेसले `StreamTx` मार्फत निरन्तर एन्ट्रीहरू पठाउँछ; क्लाइन्ट डिस्कनेक्टले तल्लो च्यानल बन्द गराउँदा, पठाउनेले तुरुन्तै त्रुटि फिर्ता गर्छ, ब्याज कार्यले छोड्न सक्छ।
- सम्पूर्ण अवस्थाहरू `Rc`, `Cell` र `RefCell` प्रयोग गर्छन्, क्रोस-कोर लक, एटमिक अपरेसन वा बक्स गरिएको future प्रवेश गराउँदैनन्।

## प्रयोग

तलको उदाहरण `examples/rpc.rs` सँग मेल खान्छ।

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// डिस्प्याचर देखाउन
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

// प्रति ब्याच एकपटक लगिङ प्रयोगकर्ता एक्स्ट्र्याक्ट गर्नु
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

// ब्याज त्रुटि देखाउन
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// ब्याज फन्सन: `?` ले एक्सट्र्याक्टर अवस्थालाई `Result<_, BizErr>` मा पार पार्छ
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// एउटा UTF-8 प्यारामिटर echo गर्नु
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

`Extract::from_ctx` ले crate को `Result` फिर्ता गर्छ, `Ctx::extract` ले `StatusErr` फिर्ता गर्छ; दुवै ठाउँका रूपान्तरणले ब्याज फन्सनले `Result<T>` वा `Result<T, BizErr>` फिर्ता गर्दा पनि सिधै `?` ले पार गर्न सक्छ।

## इन्टरफेस

- `RpcHandler`: `writes_head` र `call`, जनरेट गरिएको कोडले प्रत्येक फन्सन समूहको डिस्प्याच कार्यान्वयन गर्छ।
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` कार्यान्वयन गर्छ, सिधै `Router::put` मा जोडिन्छ, मिडियेवर तहहरू थप्न सकिन्छ।
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`।
- `Extract` र `Ext`: कस्टम एक्सट्र्याक्टर सम्झौता र ब्याज फन्सनका लागि र्याप प्रकार।
- `SetHeader`: प्रतिक्रिया हेडर थप्न र अवस्था कोड ओभरराइट गर्न। `SetCookie`: कुकी थप्न।
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`।
- `StreamTx`: `send`, `StreamItem` फ्रेम पठाउन।
- `State`, `ApiErr`, `StatusErr`, `Result`: अवस्था कोड, त्रुटि वाहक, एक्सट्र्याक्टर अवस्था र नतिजा एलियास।
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` र `decode_frame_li`: प्रतिक्रिया फ्रेम एन्कोडिङ/डिकोडिङ, जसमा `FrameRef` ले स्रोत बफर शून्य-कपी उधारोमा लिन्छ।
- `CallLi` र `RpcCfg`: अनुरोध ब्याच र सङ्ख्या, लम्बाइ, मूल अनुरोध बडी सीमा।
