use rustex1_kit::js;
use wasm_bindgen::JsValue;

fn parts() -> JsValue {
    js_sys::JSON::parse(
        r###"[
          {"key":"system","label":"System Prompt","slot":"0","tokens":19000,"tokensDisplay":"19k","frac":0.032,"offset":0.0,"pct":"3.2%"},
          {"key":"tools","label":"Tool Schemas","slot":"1","tokens":8300,"tokensDisplay":"8.3k","frac":0.014,"offset":0.032,"pct":"1.4%"},
          {"key":"user","label":"User Messages","slot":"2","tokens":58000,"tokensDisplay":"58k","frac":0.096,"offset":0.046,"pct":"9.6%"},
          {"key":"injected","label":"Injected Context","slot":"3","tokens":49000,"tokensDisplay":"49k","frac":0.081,"offset":0.142,"pct":"8.1%"},
          {"key":"assistant","label":"Assistant Messages","slot":"5","tokens":206700,"tokensDisplay":"207k","frac":0.343,"offset":0.223,"pct":"34.3%"},
          {"key":"tool_results","label":"Tool Results","slot":"7","tokens":261500,"tokensDisplay":"262k","frac":0.434,"offset":0.566,"pct":"43.4%"}
        ]"###,
    )
    .unwrap()
}

fn segments() -> JsValue {
    js_sys::JSON::parse(
        r###"[
          {"key":"model","label":"Model calls","slot":"0","value":2400000,"display":"40m","frac":0.55,"offset":0.0,"pct":"55%"},
          {"key":"tools","label":"Tool runs","slot":"1","value":1500000,"display":"25m","frac":0.35,"offset":0.55,"pct":"35%"},
          {"key":"overhead","label":"Overhead","slot":"2","value":420000,"display":"7m","frac":0.10,"offset":0.90,"pct":"10%"}
        ]"###,
    )
    .unwrap()
}

fn global_days() -> JsValue {
    let arr = js_sys::Array::new();
    let labels = ["Dec 19", "Dec 20", "Dec 21", "Dec 22", "Dec 23", "Dec 24", "Dec 25"];
    let tokens = [0.4, 0.2, 0.7, 0.35, 0.55, 0.15, 1.0];
    let cost = [0.3, 0.15, 0.8, 0.4, 0.6, 0.1, 0.95];
    for (i, label) in labels.iter().enumerate() {
        let o = js::obj();
        js::set_str(&o, "key", &format!("2026-12-{:02}", 19 + i));
        js::set_str(&o, "label", label);
        js::set_num(&o, "tokens", tokens[i] * 1_000_000.0);
        js::set_str(&o, "tokensDisplay", &format!("{:.1}M", tokens[i]));
        js::set_num(&o, "tokensFrac", tokens[i]);
        js::set_num(&o, "cost", cost[i] * 20.0);
        js::set_str(&o, "costDisplay", &format!("${:.2}", cost[i] * 20.0));
        js::set_num(&o, "costFrac", cost[i]);
        js::set_num(&o, "sessions", 12.0 + i as f64 * 3.0);
        arr.push(&o);
    }
    arr.into()
}

fn heat_days() -> JsValue {
    let arr = js_sys::Array::new();
    for i in 0..56 {
        let o = js::obj();
        let day = 1 + (i % 28);
        let level = ((i * 7 + 3) % 5) as f64;
        js::set_str(&o, "key", &format!("2026-11-{:02}", day));
        js::set_str(&o, "label", &format!("Nov {day}"));
        js::set_num(&o, "tokens", level * 120000.0);
        js::set_str(&o, "tokensDisplay", &format!("{}k", level as u32 * 120));
        js::set_num(&o, "cost", level * 1.2);
        js::set_str(&o, "costDisplay", &format!("${:.2}", level * 1.2));
        js::set_num(&o, "sessions", level + 1.0);
        js::set_num(&o, "level", level);
        js::set_bool(&o, "selected", false);
        arr.push(&o);
    }
    arr.into()
}

fn tally_rows(items: &[(&str, u64, &str, &str)]) -> JsValue {
    let arr = js_sys::Array::new();
    for (i, (label, count, last, slot)) in items.iter().enumerate() {
        let o = js::obj();
        js::set_str(&o, "key", &format!("t{i}"));
        js::set_str(&o, "label", label);
        js::set_num(&o, "count", *count as f64);
        js::set_str(&o, "countDisplay", &format!("{count}"));
        js::set_str(&o, "lastDisplay", last);
        js::set_str(&o, "slot", slot);
        arr.push(&o);
    }
    arr.into()
}

pub fn global() -> JsValue {
    let sessions = js_sys::JSON::parse(
        r###"[
          {"key":"s1","id":"9fd43989fd8b4cb85b5facc3f46893d9","shortId":"9fd439","title":"How agent harnesses load skills","group":"random","team":"home","activity":"random","project":"harness","agent":"researcher","model":"deepseek","status":"ready","updatedLabel":"Dec 25 15:26","turnsDisplay":"2","tokensDisplay":"35.0M","costDisplay":"$2.35","cacheHit":"99.3%","contextPct":"57.5%","toolCallsDisplay":"39","composition":[{"key":"system","label":"System","slot":"0","frac":0.1,"tokensDisplay":"3.5M"},{"key":"assistant","label":"Assistant","slot":"5","frac":0.6,"tokensDisplay":"21M"},{"key":"tool_results","label":"Tool Results","slot":"7","frac":0.3,"tokensDisplay":"10.5M"}]},
          {"key":"s2","id":"99dc632a91f9f56cd6b190757c9c1608","shortId":"99dc63","title":"obs video recording","group":"random","team":"home","activity":"random","project":"home","agent":"homie","model":"local","status":"ready","updatedLabel":"Dec 25 14:02","turnsDisplay":"103","tokensDisplay":"428.0M","costDisplay":"$63.51","cacheHit":"98.8%","contextPct":"42.1%","toolCallsDisplay":"312","composition":[{"key":"system","label":"System","slot":"0","frac":0.08,"tokensDisplay":"34M"},{"key":"user","label":"User","slot":"2","frac":0.12,"tokensDisplay":"51M"},{"key":"tool_results","label":"Tool Results","slot":"7","frac":0.8,"tokensDisplay":"343M"}]}
        ]"###,
    )
    .unwrap();
    js_sys::JSON::parse(&format!(
        r###"{{
          "ok": true, "range": "30d", "rangeLabel": "Last 30 days",
          "note": "",
          "kpi": {{
            "sessionsDisplay": "179", "sessionsSub": "across 2 groups", "tokensDisplay": "5.3B",
            "turnsDisplay": "11k", "costDisplay": "$63.51", "inputDisplay": "5.1B", "outputDisplay": "142M",
            "cacheHit": "98.79%", "cachedDisplay": "4.9B", "toolCallsDisplay": "53.8k",
            "toolSub": "25h19m", "activeDisplay": "86h32m", "activeSub": "36.5k model calls"
          }},
          "usage": {{"title":"Last 30 Days","sub":"Daily buckets across selected sessions","days":{}}},
          "heatmap": {{"title":"Activity","sub":"Last 8 weeks of daily spent tokens","days":{},"months":[{{"key":"m0","label":"Nov","col":0}},{{"key":"m4","label":"Dec","col":4}}],"weeks":8,"selected":""}},
          "tokens": {{"title":"Token Stats","sub":"5.3B tokens across the selected range","totalDisplay":"5.3B","parts":{},"segments":{}}},
          "timing": {{"activeDisplay":"86h32m","tpsDisplay":"205 tok/s","ttftDisplay":"204ms","calls":36500,"segments":{}}},
          "tallies": {{
            "tools":{{"title":"Tool Calls","sub":"What ran, how often, and how recently","rows":{}}},
            "commands":{{"title":"Command Executions","sub":"Programs the agent leaned on","rows":{}}},
            "skills":{{"title":"Skill Loads","sub":"Skills injected or loaded","rows":{}}}
          }},
          "toolPerf": {{"noun":"tools","summary":{{"totalCallsDisplay":"508","uniqueDisplay":"2","failuresDisplay":"3","failureRate":"0.6%","totalDisplay":"4h2m","avgDisplay":"28s","slowDisplay":"6","totalCalls":508,"unique":2,"failures":3,"totalMs":14520000,"avgMs":28582,"slowCount":6,"slowThreshold":10000}},"attention":{{"slowest":{{"name":"web_researcher__search","value":"4m5s","sub":"ok · Dec 25 15:38","detail":"Compare harnesses"}},"mostFailed":{{"name":"web_researcher__search","value":"3 failures","sub":"1.6% · 188 calls"}},"mostRepeated":{{"name":"sandbox__bash","value":"320 calls","sub":"16m32s total"}},"mostBackgrounded":null}},"functions":[{{"key":"fn-0","label":"sandbox__bash","slot":"1","calls":320,"callsDisplay":"320","failures":0,"failuresDisplay":"0","failureRate":"0.0%","avgDisplay":"3.1s","totalDisplay":"16m32s","slowestDisplay":"2m14s","slowCount":2,"slowDisplay":"2","lastDisplay":"Dec 25 14:42"}},{{"key":"fn-1","label":"web_researcher__search","slot":"0","calls":188,"callsDisplay":"188","failures":3,"failuresDisplay":"3","failureRate":"1.6%","avgDisplay":"1m12s","totalDisplay":"3h45m","slowestDisplay":"4m5s","slowCount":4,"slowDisplay":"4","lastDisplay":"Dec 25 15:38"}}],"calls":[{{"key":"call-1","durationMs":245000,"name":"web_researcher__search","sessionId":"s1","sessionShort":"9fd439","sessionTitle":"How agent harnesses load skills","durationDisplay":"4m5s","atLabel":"Dec 25 15:38","status":"ok","at":"2026-12-25T15:38:00Z","input":"Compare harnesses","output":"## Short summary\n\nMost harnesses use progressive disclosure…"}},{{"key":"call-2","durationMs":3100,"name":"sandbox__bash","sessionId":"s2","sessionShort":"99dc63","sessionTitle":"obs video recording","durationDisplay":"3.1s","atLabel":"Dec 25 14:42","status":"error","at":"2026-12-25T14:42:00Z","input":"ls -la","output":"error: permission denied"}}]}},
          "commandPerf": {{"noun":"programs","summary":{{"totalCallsDisplay":"1,604","uniqueDisplay":"4","failuresDisplay":"2","failureRate":"0.1%","totalDisplay":"2h22m","avgDisplay":"5.3s","slowDisplay":"12","totalCalls":1604,"unique":4,"failures":2,"totalMs":8520000,"avgMs":5311,"slowCount":12,"slowThreshold":10000}},"attention":{{"slowest":{{"name":"sleep","value":"30s","sub":"ok · Dec 17 01:51","detail":"sleep 30"}},"mostFailed":{{"name":"curl","value":"2 failures","sub":"12% · 17 runs"}},"mostRepeated":{{"name":"cd","value":"1,604 calls","sub":"1h12m total"}},"mostBackgrounded":null}},"functions":[{{"key":"fn-0","label":"cd","slot":"2","calls":1604,"callsDisplay":"1,604","failures":0,"failuresDisplay":"0","failureRate":"0.0%","avgDisplay":"1.2s","totalDisplay":"1h12m","slowestDisplay":"8s","slowCount":4,"slowDisplay":"4","lastDisplay":"Dec 17 02:06"}},{{"key":"fn-1","label":"sleep","slot":"3","calls":332,"callsDisplay":"332","failures":0,"failuresDisplay":"0","failureRate":"0.0%","avgDisplay":"9.4s","totalDisplay":"52m","slowestDisplay":"30s","slowCount":12,"slowDisplay":"12","lastDisplay":"Dec 17 01:51"}}],"calls":[{{"key":"call-c1","durationMs":1200,"name":"cd","sessionShort":"99dc63","sessionTitle":"obs video recording","durationDisplay":"1.2s","atLabel":"Dec 17 02:06","status":"ok","input":"cd ~/dev/dsh-context-ppt && python3 - <<'PY'","output":"ok"}}]}},
          "groups":[{{"key":"random","label":"random","countDisplay":"170"}},{{"key":"home","label":"home","countDisplay":"9"}}],
          "sessions":{},
          "query":"","group":"","sort":"recent","day":""
        }}"###,
        global_days().as_string().unwrap_or_else(|| "[]".into()),
        heat_days().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        segments().as_string().unwrap_or_else(|| "[]".into()),
        tally_rows(&[("bash", 29000, "Dec 25 15:20", "0"), ("grep", 6300, "Dec 25 15:18", "1")]).as_string().unwrap_or_else(|| "[]".into()),
        tally_rows(&[("echo", 2050, "Dec 25 15:10", "2"), ("python3", 1800, "Dec 25 15:12", "3")]).as_string().unwrap_or_else(|| "[]".into()),
        tally_rows(&[("code-review", 254, "Dec 24 12:00", "4")]).as_string().unwrap_or_else(|| "[]".into()),
        sessions.as_string().unwrap_or_else(|| "[]".into()),
    ))
    .unwrap_or_else(|_| js::obj().into())
}

pub fn session() -> JsValue {
    js_sys::JSON::parse(&format!(
        r###"{{
          "ok": true, "note": "",
          "session": {{"id":"9fd43989fd8b4cb85b5facc3f46893d9","title":"How agent harnesses load skills","agent":"researcher","model":"deepseek","status":"ready","team":"home","activity":"random","project":"harness","contextWindow":1000000}},
          "stats": {{"turnsDisplay":"36","stepsDisplay":"993","humanInputsDisplay":"52","toolCallsDisplay":"53","toolDisplay":"25m19s","inputDisplay":"5.1B","outputDisplay":"142M","totalDisplay":"5.3B","cacheHit":"99.3%","cachedDisplay":"4.9B","costDisplay":"$2.35","skillLoadsDisplay":"2","activeDisplay":"86h32m","modelDisplay":"40m","answersDisplay":"35","participants":4}},
          "current": {{"usedDisplay":"602.5K","windowDisplay":"1.0M","pct":"57.5%","parts":{},"segments":{}}},
          "timing": {{"activeDisplay":"40m","tpsDisplay":"258 tok/s","ttftDisplay":"204ms","calls":993,"segments":{}}},
          "timeline": [
            {{"seq":1,"key":"step-1","label":"T1·S1","turn":1,"step":1,"total":12000,"totalDisplay":"12k","barPct":14,"atLabel":"Dec 25 15:20","parts":{},"outputDisplay":"3.6k","cacheHit":"99.3%","durationDisplay":"25s","costDisplay":"$0.00"}},
            {{"seq":2,"key":"step-2","label":"T2·S1","turn":2,"step":1,"total":602500,"totalDisplay":"603k","barPct":100,"atLabel":"Dec 25 15:26","parts":{},"outputDisplay":"215","cacheHit":"99.97%","durationDisplay":"4m","costDisplay":"$0.02"}}
          ],
          "browser": {{
            "selectedSeq":2,"selectedLabel":"Turn 36 · Step 3 of 3","live":true,
            "actualPrompt":"602.8k","actualOutput":"215","actualCache":"99.97%",
            "categories":[{{"key":"system","label":"System Prompt","slot":"0","countDisplay":"1","tokensDisplay":"19k"}},{{"key":"tool_results","label":"Tool Results","slot":"7","countDisplay":"535","tokensDisplay":"105.6k"}}],
            "items":[
              {{"key":"n1","seq":3,"label":"System prompt","catLabel":"System Prompt","slot":"0","kind":"system","toolName":"","tokensDisplay":"19k","atLabel":"Dec 25 15:20","preview":"Your name is researcher. You are my online research assistant.","status":""}},
              {{"key":"n2","seq":68,"label":"web_researcher__search result","catLabel":"Tool Results","slot":"7","kind":"tool_result","toolName":"web_researcher__search","tokensDisplay":"105.6k","atLabel":"Dec 25 15:26","preview":"## Short summary\n\nMost harnesses use progressive disclosure…","status":"ok"}}
            ]
          }},
          "events":[
            {{"seq":4,"label":"Injected context","detail":"--- Fri, Dec 25 --- 15:24 [Bob] in agentic chat systems…","atLabel":"Dec 25 15:20","kind":"inject","tokensDisplay":"4k"}},
            {{"seq":6,"label":"User message","detail":"How many images are there?","atLabel":"Dec 25 15:26","kind":"user","tokensDisplay":"8"}}
          ],
          "info":[
            {{"label":"Session","value":"How agent harnesses load skills","mono":false}},
            {{"label":"Agent","value":"researcher","mono":true}},
            {{"label":"Model","value":"deepseek","mono":true}},
            {{"label":"Scope","value":"home/random","mono":true}},
            {{"label":"Context window","value":"1.0M","mono":true}}
          ],
          "tallies": {{
            "commands":{{"title":"Commands","sub":"What ran","rows":{}}},
            "skills":{{"title":"Skills","sub":"Skill loads","rows":{}}},
            "files":{{"title":"File Activity","sub":"Touched files","rows":{}}}
          }}
        }}"###,
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        segments().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        tally_rows(&[("python3", 670, "Dec 25 15:20", "2"), ("grep", 287, "Dec 25 15:18", "3")]).as_string().unwrap_or_else(|| "[]".into()),
        tally_rows(&[("code-review", 1, "Dec 25 15:10", "4")]).as_string().unwrap_or_else(|| "[]".into()),
        tally_rows(&[("src/main.rs", 12, "Dec 25 15:22", "0")]).as_string().unwrap_or_else(|| "[]".into()),
    ))
    .unwrap_or_else(|_| js::obj().into())
}

pub fn cycle() -> JsValue {
    js_sys::JSON::parse(&format!(
        r###"{{
          "ok": true, "note": "",
          "selectedAgent":"coord-117",
          "summary": {{
            "runId":117,"number":2,"name":"smoke-demo","title":"go","state":"success","stateTone":"done","error":"",
            "triggerSource":"manual","createdBy":"Bob","elapsedDisplay":"1s","agent":3,"agents":4,"runningAgents":0,
            "stages":3,"tasks":0,"workTotal":3,"workDone":3,"workRunning":0,"workPending":0,
            "interactions":3,"messages":0,"tokensDisplay":"35.0M","costDisplay":"$2.35","activeDisplay":"40m",
            "coordinatorTokens":"12.0M","coordinator":"foreman"
          }},
          "agents":[
            {{"id":"coord-117","name":"foreman","role":"Coordinator","stage":"coordinator","stageTitle":"Coordinator","state":"success","stateTone":"done","tokensDisplay":"12.0M","costDisplay":"$0.80","stepsDisplay":"120","activeDisplay":"10m","parts":{}}},
            {{"id":"stage-0-one","name":"foreman","role":"Stage worker","stage":"one","stageTitle":"One","state":"success","stateTone":"done","tokensDisplay":"9.0M","costDisplay":"$0.50","stepsDisplay":"80","activeDisplay":"10m","parts":{}}},
            {{"id":"stage-1-two","name":"implementer","role":"Stage worker","stage":"two","stageTitle":"Two","state":"success","stateTone":"done","tokensDisplay":"8.0M","costDisplay":"$0.60","stepsDisplay":"70","activeDisplay":"10m","parts":{}}}
          ],
          "interactions":[
            {{"key":"e1","from":"coord-117","to":"stage-0-one","fromName":"foreman","toName":"foreman","kind":"invoke","label":"foreman → one","detail":"","atLabel":"3:27 AM"}},
            {{"key":"e2","from":"stage-0-one","to":"stage-1-two","fromName":"foreman","toName":"implementer","kind":"transition","label":"one → two","detail":"transition one → two","atLabel":"3:27 AM"}}
          ],
          "workItems":[
            {{"key":"w1","id":1,"title":"One","stage":"one","worker":"foreman","state":"success","stateTone":"done","sessionId":"s1","prompt":"echo one","startLabel":"3:27 AM","durationDisplay":"1s"}},
            {{"key":"w2","id":2,"title":"Two","stage":"two","worker":"implementer","state":"success","stateTone":"done","sessionId":"s2","prompt":"echo two","startLabel":"3:27 AM","durationDisplay":"1s"}}
          ],
          "notifications":[],
          "timeline":[
            {{"seq":"coord-117","key":"coord-117","label":"foreman · Coordinator","turn":1,"step":1,"total":12000000,"totalDisplay":"12.0M","barPct":100,"parts":{},"cacheHit":"99%","durationDisplay":"10m","costDisplay":"$0.80"}},
            {{"seq":"stage-0-one","key":"stage-0-one","label":"foreman · One","turn":2,"step":1,"total":9000000,"totalDisplay":"9.0M","barPct":75,"parts":{},"cacheHit":"98%","durationDisplay":"10m","costDisplay":"$0.50"}}
          ],
          "events":[
            {{"key":"ev1","stage":"one","kind":"stage_start","label":"Stage started","message":"stage 'one' started (visit 1)","atLabel":"3:27 AM"}},
            {{"key":"ev2","stage":"one","kind":"stage_end","label":"Stage ended","message":"stage 'one' success","atLabel":"3:27 AM"}}
          ],
          "info":[
            {{"label":"Cycle","value":"smoke-demo #2","mono":true}},
            {{"label":"State","value":"success","mono":false}},
            {{"label":"Trigger","value":"manual","mono":true}},
            {{"label":"Coordinator","value":"foreman","mono":true}}
          ]
        }}"###,
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
        parts().as_string().unwrap_or_else(|| "[]".into()),
    ))
    .unwrap_or_else(|_| js::obj().into())
}
