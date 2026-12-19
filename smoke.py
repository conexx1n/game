import ctypes as c, subprocess, time, pathlib, struct, zlib, tempfile
from ctypes import wintypes as w
base=pathlib.Path(__file__).resolve().parent
u=c.windll.user32; g=c.windll.gdi32
u.SetProcessDPIAware()
for f in [u.GetDC,g.CreateCompatibleDC,g.CreateCompatibleBitmap,g.SelectObject]: f.restype=c.c_void_p
ptr=c.c_void_p
with tempfile.TemporaryDirectory(dir=base/'target') as tmp:
 import sys
 p=subprocess.Popen([str(base/'target/debug'/(sys.argv[1] if len(sys.argv)>1 else 'echo_of_ryan.exe'))],cwd=tmp)
 try:
  windows=[]
  @c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)
  def enum(h,_):
   pid=w.DWORD();u.GetWindowThreadProcessId(h,c.byref(pid))
   title=c.create_unicode_buffer(256);u.GetWindowTextW(h,title,256)
   if pid.value==p.pid and u.IsWindowVisible(h) and 'Echo of Ryan' in title.value: windows.append(h)
   return True
  for _ in range(150):
   if p.poll() is not None: raise RuntimeError(p.returncode)
   u.EnumWindows(enum,0)
   if windows: break
   time.sleep(.1)
  h=ptr(windows[0]);time.sleep(4)
  def capture(name):
   if p.poll() is not None: raise RuntimeError(p.returncode)
   r=w.RECT();u.GetClientRect(h,c.byref(r));a,b=r.right,r.bottom
   dc=ptr(u.GetDC(h));mem=ptr(g.CreateCompatibleDC(dc));bmp=ptr(g.CreateCompatibleBitmap(dc,a,b));old=ptr(g.SelectObject(mem,bmp));u.PrintWindow(h,mem,3);g.SelectObject(mem,old)
   buf=c.create_string_buffer(a*b*4);info=struct.pack('<IiiHHIIiiII',40,a,-b,1,32,0,0,0,0,0,0);g.GetDIBits(mem,bmp,0,b,buf,info,0);g.DeleteObject(bmp);g.DeleteDC(mem);u.ReleaseDC(h,dc)
   x=buf.raw;rgb=bytearray(a*b*3);rgb[::3]=x[2::4];rgb[1::3]=x[1::4];rgb[2::3]=x[::4]
   def chunk(t,v):return struct.pack('>I',len(v))+t+v+struct.pack('>I',zlib.crc32(t+v))
   data=b''.join(b'\0'+rgb[j*a*3:(j+1)*a*3] for j in range(b));(base/'target'/name).write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',a,b,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(data))+chunk(b'IEND',b''));print(name,a,b,len(set(x)))
  capture('menu.png')
  def press(v,scan):
   u.PostMessageW(h,256,v,1|(scan<<16));time.sleep(.22);u.PostMessageW(h,257,v,1|(scan<<16)|0xc0000000);time.sleep(1)
  r=w.RECT();u.GetClientRect(h,c.byref(r));scale=min(r.right/1280,r.bottom/720)
  def coords(x,y):return round(r.right/2+(x-640)*scale),round(r.bottom/2+(y-360)*scale)
  def point(x,y):
   a,b=coords(x,y);return a|(b<<16)
  pos=point(210,414);u.GetForegroundWindow.restype=ptr
  original=w.POINT();u.GetCursorPos(c.byref(original));origin=w.POINT();u.ClientToScreen(h,c.byref(origin))
  if '--storage' in sys.argv and u.GetForegroundWindow()==h.value:
   a,b=coords(210,414);u.SetCursorPos(origin.x+a,origin.y+b);time.sleep(.4)
   try:
    u.PostMessageW(h,512,0,pos);time.sleep(.3);u.PostMessageW(h,513,1,pos);time.sleep(.2);u.PostMessageW(h,514,0,pos);time.sleep(1.5)
   finally:
    if u.GetForegroundWindow()==h.value:u.SetCursorPos(original.x,original.y)
  checkpoint=pathlib.Path(tmp)/'saves'/'checkpoint.json'
  print('menu click:',checkpoint.exists())
  for _ in range(3):
   if checkpoint.exists():break
   press(13,28)
  assert checkpoint.exists(),"game not started"
  capture('world.png');press(69,18);capture('bag.png');press(69,18);press(80,25);capture('skills.png');press(80,25)
  import json
  if checkpoint.exists():
   data=json.loads(checkpoint.read_text(encoding='utf8'));state=data['game']
   state.update(x=0,depth=-285);state["life"]["time"]=450;state["torch"]=True;state["face_z"]=-1;state["face"]=0;checkpoint.write_text(json.dumps(data),encoding="utf8");press(120,67);capture("night.png");state["life"]["time"]=110
   state.update(x=84,depth=-88);checkpoint.write_text(json.dumps(data),encoding='utf8');press(120,67);press(70,33);capture('storage.png')
   if '--storage' in sys.argv:
    u.SetForegroundWindow(h);time.sleep(.4)
   original=w.POINT();u.GetCursorPos(c.byref(original));origin=w.POINT();u.ClientToScreen(h,c.byref(origin))
   u.GetForegroundWindow.restype=ptr
   try:
    for msg,buttons,x,y in [(512,0,210,223),(513,1,210,223),(512,1,625,310),(512,1,1053,492),(514,0,1053,492)]:
     if u.GetForegroundWindow()!=h.value:print('test window not focused');break
     a,b=coords(x,y);u.SetCursorPos(origin.x+a,origin.y+b);time.sleep(.15)
     u.PostMessageW(h,msg,buttons,point(x,y));time.sleep(.35)
   finally:
    if u.GetForegroundWindow()==h.value:u.SetCursorPos(original.x,original.y)
   capture('storage_after.png');press(70,33);press(116,63)
   saved=json.loads(checkpoint.read_text(encoding='utf8'))['game'];print('drag to last cell:',saved.get('layout',[None])[-1])
   if '--storage' in sys.argv:sys.exit(0)
   for x,z,name in [(-305,49,'sewer'),(-226,-138,'diner')]:
    state.update(x=x,depth=z);checkpoint.write_text(json.dumps(data),encoding='utf8');press(120,67);press(70,33);capture(name+'.png')
 finally:
  if p.poll() is None:
   if windows:u.PostMessageW(ptr(windows[0]),16,0,0)
   try:p.wait(4)
   except subprocess.TimeoutExpired:p.terminate();p.wait()
