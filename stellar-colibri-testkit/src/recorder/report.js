"use strict";
const get = id => document.getElementById(id);
const {report, summary, profiles} = JSON.parse(get("evidence").textContent);
const records = report.records;
function el(tag,text,cls) {
  const n = document.createElement(tag);
  if (text != null) n.textContent = text;
  if (cls) n.className = cls;
  return n;
}
function table(headings, rows) {
  const box=el("div",null,"box"), t=el("table"), head=el("thead"), tr=el("tr"), body=el("tbody");
  for(const name of headings) tr.append(el("th",name));
  head.append(tr);
  for(const cells of rows) {
    const row=el("tr");
    for(const v of cells) row.append(el("td",v ?? "–"));
    body.append(row);
  }
  t.append(head,body); box.append(t); return box;
}
function fmt(x) {return x == null ? "–" : x.toLocaleString("en-US",{maximumFractionDigits:3});}
const stamp = report.complete ? "Complete" : "Incomplete";
get("meta").append(el("code",report.runId),el("span","Exit "+(report.exitCode ?? "–")),el("span",stamp,"pill "+(report.complete?"passed":"unknown")));
for (const [label,key,cls] of [["Tests","tests"],["Passed","passed","good"],["Failed","failed","bad"],["Skipped","skipped"],["Unknown","unknown"],["Executions","executions"],["Execution errors","executionErrors","bad"]]){
  const field=el("div");
  field.append(el("small",label), el("strong",fmt(summary[key]),summary[key] ? cls : ""));
  get("stats").append(field);
}
if(report.diagnostics.length) {
  const notes=get("diagnostics"); notes.hidden=false; notes.className="note";
  notes.append(el("b","Recorder diagnostics"));
  for(const text of report.diagnostics) notes.append(el("p",text));
}
const byId=new Map(records.map(r=>[r.id,r]));
const name = r => r?.path?.join(" › ") || r?.name;
const outcome = r=>r.runnerStatus || r.status;
function jsonPanel(label,value) {
  const panel=el("details"); panel.append(el("summary",label));
  panel.addEventListener("toggle",()=>{
    if(panel.open && panel.children.length===1) panel.append(el("pre",JSON.stringify(value,null,2)));
  });
  return panel;
}
function execution(body,e) {
  body.append(el("p",[e.kind,e.client,e.chain,e.network].filter(Boolean).join(" · ")));
  if(e.contract) body.append(el("p",e.contract+" / "+e.method));
  if(e.hash) body.append(el("p","Transaction "+e.hash));
  if(e.innerHash) body.append(el("p","Inner transaction "+e.innerHash));
  if(e.feeCharged!=null) body.append(el("p","Fee charged "+e.feeCharged+" stroops"));
  if(e.simulations.length) body.append(el("h2","Simulation budgets"),table(["Stage","Instructions","Read bytes","Write bytes","Read-only","Read-write","Minimum fee"],e.simulations.map(s=>[s.stage,fmt(s.instructions),fmt(s.diskReadBytes),fmt(s.writeBytes),s.readOnlyEntries,s.readWriteEntries,s.minResourceFee])));
  if(e.events) body.append(el("h2","Confirmed events"),table(["Contract","System","Diagnostic","Omitted"],[[e.events.contractCount,e.events.systemCount,e.events.diagnosticCount,e.events.omitted]]));
  if(e.ledgerChanges) {
    const c=e.ledgerChanges;
    body.append(el("h2","Ledger changes"),table(["Created","Updated","Removed","Restored","TTL extended","TTL unknown"],[[c.created,c.updated,c.removed,c.restored,c.ttlExtended,c.ttlUnknown]]));
  }
  if(e.stages.length) body.append(el("h2","Pipeline stages"),table(["Step","Result","Duration (ms)","Error"],e.stages.map(s=>[s.name,s.status,fmt(s.durationMs),s.error?.message])));
  for (const [label,v] of [["Operations",e.operationDetails],["Submission",e.submitted],["Authorization",e.authorization],["Resource fees",e.resourceFees],["Events",e.events?.items],["Ledger entries",e.ledgerChanges?.items]]){
    if(v) body.append(jsonPanel(label,v));
  }
}
function card(r) {
  const details=el("details",null,"case");
  const title=el("summary");
  if(r.durationMs!=null) title.append(el("small",fmt(r.durationMs)+" ms","num"));
  title.append(el("span",outcome(r),"pill "+outcome(r)),el("span",r.kind,"tag"),el("span",name(r),"label"));
  details.append(title);
  details.addEventListener("toggle",()=>{
    if(!details.open || details.children.length>1) return;
    const body=el("div",null,"body");
    body.append(el("p",[r.file,r.startedAt,name(byId.get(r.testId)),name(byId.get(r.callId))].filter(Boolean).join(" · ")));
    if(r.runnerStatus) body.append(el("p","Runner "+r.runnerStatus+" · Callback "+r.status));
    if(r.error) body.append(el("pre",JSON.stringify(r.error,null,2),"bad"));
    if(r.execution) execution(body,r.execution);
    if(r.data!=null) body.append(jsonPanel("Observed data",r.data));
    body.append(jsonPanel("Full record",r)); details.append(body);
  });
  return details;
}
function profile(p) {
  const box=el("details",null,"case");
  const title=[p.client,p.kind,p.method||p.contract,p.executions+" executions"].filter(Boolean).join(" · ");
  box.append(el("summary",title,"label"));
  const body=el("div",null,"body");
  body.append(el("p",[p.network,p.contract].filter(Boolean).join(" · ")));
  const rows=[];
  for(const [label,v] of [["Time (ms)",p.durationMs],["Instructions",p.instructions],["Disk read (bytes)",p.diskReadBytes],["Writes (bytes)",p.writeBytes]]){
    if (v) rows.push([label,v.count,fmt(v.min),fmt(v.mean),fmt(v.p50),fmt(v.p95),fmt(v.max),fmt(v.standardDeviation),fmt(v.variance)]);
  }
  body.append(table(["Measure","Samples","Min","Mean","p50","p95","Max","Std. dev.","Variance"],rows));
  box.append(body);return box;
}
let view="observations", limit=100;
const kinds=get("kind"), statusFilter=get("status"), query=get("search");
function options(select,values){
  select.options.length=1;
  for(const label of [...new Set(values)].sort()) select.add(new Option(label,label));
}
function visible(r) {
  if(view==="executions" && !r.execution) return false;
  if(kinds.value && kinds.value!==r.kind) return false;
  if(!statusFilter.hidden && statusFilter.value && outcome(r)!==statusFilter.value) return false;
  const q=query.value.trim().toLowerCase();
  if(!q) return true;
  const e=r.execution||r;
  return [name(r),r.file,e.hash,e.innerHash,e.method,e.contract,e.client,e.network,name(byId.get(r.testId))].join(" ").toLowerCase().includes(q);
}
function render(){
  const data=view==="profiles"?profiles:records;
  const hits=data.filter(visible);
  const results=get("results");
  results.replaceChildren(...hits.slice(0,limit).map(view==="profiles"?profile:card));
  if(!hits.length) results.append(el("p","No matching "+view,"empty"));
  get("count").textContent=fmt(hits.length)+" "+view;
  get("more").hidden=limit>=hits.length;
}
function changeView(next){
  view=next;limit=100;
  for(const b of document.querySelectorAll("[data-tab]")) b.setAttribute("aria-pressed",String(b.dataset.tab===view));
  kinds.hidden=view==="executions"; statusFilter.hidden=view==="profiles";
  options(kinds,(view==="profiles"?profiles:records).map(r=>r.kind));
  options(statusFilter,records.map(outcome));render();
}
for(const b of document.querySelectorAll("[data-tab]")) b.addEventListener("click",()=>changeView(b.dataset.tab));
for(const f of [kinds,statusFilter,query]) f.addEventListener("input",()=>{limit=100;render();});
get("clear").addEventListener("click",()=>{query.value="";changeView(view);});
get("more").addEventListener("click",()=>{limit+=100;render();});
changeView(view);
