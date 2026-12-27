#[allow(clippy::all,unused_parens)]
fn advance(g:&mut Game,block:u16)->u16 {match block {
0x900=>{
g.cycles+=3;return 0xb98;
},
0x903=>{
g.cycles+=2;g.x=g.nz(178);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(2313);return 0x1a26;
},
0x90a=>{
g.cycles+=2;g.a=g.nz(172);
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=6;g.call(2322);return 0xfff4;
},
0x913=>{
g.cycles+=3;g.state[118]=g.x;
g.cycles+=3;g.state[119]=g.y;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[96]=g.a;
g.cycles+=2;g.a=g.nz(84);
g.cycles+=3;g.state[40]=g.a;
g.cycles+=2;g.x=g.nz(220);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(2341);return 0x1a26;
},
0x926=>{
g.cycles+=6;g.call(2344);return 0x95c;
},
0x929=>{
g.cycles+=3;g.state[100]=g.a;
g.cycles+=2;g.x=g.nz(233);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(2353);return 0x1a26;
},
0x932=>{
g.cycles+=6;g.call(2356);return 0x95c;
},
0x935=>{
g.cycles+=3;g.state[99]=g.a;
g.cycles+=2;g.x=g.nz(248);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(2365);return 0x1a26;
},
0x93e=>{
g.cycles+=6;g.call(2368);return 0x95c;
},
0x941=>{
g.cycles+=3;g.state[98]=g.a;
g.cycles+=2;g.x=g.nz(7);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=6;g.call(2377);return 0x1a26;
},
0x94a=>{
g.cycles+=6;g.call(2380);return 0x95c;
},
0x94d=>{
g.cycles+=3;g.state[97]=g.a;
g.cycles+=2;g.x=g.nz(23);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=6;g.call(2389);return 0x1a26;
},
0x956=>{
g.cycles+=6;g.call(2392);return 0x95c;
},
0x959=>{
g.cycles+=3;g.state[101]=g.a;
g.cycles+=6;return g.resume();
},
0x95c=>{
g.cycles+=2;g.a=g.nz(121);
g.cycles+=2;g.x=g.nz(128);
g.cycles+=6;g.call(2402);return 0xfff4;
},
0x963=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x096b;}
g.cycles+=2;g.x=g.nz(0);
g.cycles+=3;return 0x983;
},
0x96b=>{
g.cycles+=2;g.a=g.nz(121);
g.cycles+=2;g.x=g.nz(129);
g.cycles+=6;g.call(2417);return 0xfff4;
},
0x972=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x097a;}
g.cycles+=2;g.x=g.nz(1);
g.cycles+=3;return 0x983;
},
0x97a=>{
g.cycles+=2;g.a=g.nz(122);
g.cycles+=6;g.call(2430);return 0xfff4;
},
0x97f=>{
g.cycles+=2;g.compare(g.x,255);
g.cycles+=2;if g.z {g.cycles+=1;return 0x095c;}
0x983},
0x983=>{
g.cycles+=3;g.state[136]=g.x;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=3;g.state[137]=g.a;
g.cycles+=3;g.y=g.nz(g.state[96]);
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.nz(g.a&15);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.nz(g.a&240);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[141]=g.a;
g.cycles+=3;g.state[142]=g.a;
0x99c},
0x99c=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=4+u64::from((40&255)+g.y as usize>255);g.compare(g.a,g.state[40+g.y as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x095c;}
g.cycles+=4+u64::from((40&255)+g.y as usize>255);g.a=g.nz(g.state[40+g.y as usize]);
g.cycles+=2;g.a=g.nz(g.a&15);
g.cycles+=3;g.compare(g.a,g.state[139]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x09ad;}
g.cycles+=5;g.state[141]=g.nz(g.state[141].wrapping_add(1));
0x9ad},
0x9ad=>{
g.cycles+=4+u64::from((40&255)+g.y as usize>255);g.a=g.nz(g.state[40+g.y as usize]);
g.cycles+=2;g.a=g.nz(g.a&240);
g.cycles+=3;g.compare(g.a,g.state[140]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x09b8;}
g.cycles+=5;g.state[142]=g.nz(g.state[142].wrapping_add(1));
0x9b8},
0x9b8=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x099c;}
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x09d4;}
g.cycles+=3;g.a=g.nz(g.state[142]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x09d4;}
g.cycles+=2;g.a=g.nz(214);
g.cycles+=2;g.x=g.nz(1);
g.cycles+=2;g.y=g.nz(0);
g.cycles+=6;g.call(2507);return 0xfff4;
},
0x9cc=>{
g.cycles+=2;g.a=g.nz(7);
g.cycles+=6;g.call(2512);return 0xffee;
},
0x9d1=>{
g.cycles+=3;return 0x95c;
},
0x9d4=>{
g.cycles+=5;g.state[96]=g.nz(g.state[96].wrapping_add(1));
g.cycles+=3;g.y=g.nz(g.state[96]);
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=5;g.state[40+g.y as usize]=g.a;
0x9dc},
0x9dc=>{
g.cycles+=2;g.compare(g.x,2);
g.cycles+=2;if g.c {g.cycles+=1;return 0x09f2;}
g.cycles+=2;g.compare(g.x,0);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x09eb;}
g.cycles+=2;g.x=g.nz(138);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0x9eb=>{
g.cycles+=2;g.x=g.nz(144);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0x9f2=>{
g.cycles+=3;g.y=g.nz(g.state[136]);
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=2;g.compare(g.a,33);
g.cycles+=2;if !g.c {g.cycles+=2;return 0x0a10;}
g.cycles+=2;g.compare(g.a,127);
g.cycles+=2;if g.c {g.cycles+=2;return 0x0a10;}
g.cycles+=3;g.push(g.a);
g.cycles+=2;g.a=g.nz(39);
g.cycles+=6;g.call(2563);return 0xffee;
},
0xa04=>{
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=6;g.call(2567);return 0xffee;
},
0xa08=>{
g.cycles+=2;g.a=g.nz(39);
g.cycles+=6;g.call(2572);return 0xffee;
},
0xa0d=>{
g.cycles+=3;return 0xaaf;
},
0xa10=>{
g.cycles+=2;g.compare(g.a,0);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a1b;}
g.cycles+=2;g.x=g.nz(38);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa1b=>{
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a26;}
g.cycles+=2;g.x=g.nz(42);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa26=>{
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a31;}
g.cycles+=2;g.x=g.nz(52);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa31=>{
g.cycles+=2;g.compare(g.a,27);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a3c;}
g.cycles+=2;g.x=g.nz(63);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa3c=>{
g.cycles+=2;g.compare(g.a,32);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a47;}
g.cycles+=2;g.x=g.nz(70);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa47=>{
g.cycles+=2;g.compare(g.a,127);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a52;}
g.cycles+=2;g.x=g.nz(76);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa52=>{
g.cycles+=2;g.compare(g.a,13);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a5d;}
g.cycles+=2;g.x=g.nz(83);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa5d=>{
g.cycles+=2;g.compare(g.a,139);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a68;}
g.cycles+=2;g.x=g.nz(90);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa68=>{
g.cycles+=2;g.compare(g.a,140);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a73;}
g.cycles+=2;g.x=g.nz(95);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa73=>{
g.cycles+=2;g.compare(g.a,141);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a7e;}
g.cycles+=2;g.x=g.nz(106);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa7e=>{
g.cycles+=2;g.compare(g.a,142);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a89;}
g.cycles+=2;g.x=g.nz(118);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa89=>{
g.cycles+=2;g.compare(g.a,143);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0a94;}
g.cycles+=2;g.x=g.nz(129);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=3;return 0xaac;
},
0xa94=>{
g.cycles+=2;g.compare(g.a,128);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x0aaf;}
g.cycles+=2;g.compare(g.a,138);
g.cycles+=2;if g.c {g.cycles+=1;return 0x0aaf;}
g.cycles+=3;g.push(g.a);
g.cycles+=2;g.a=g.nz(102);
g.cycles+=6;g.call(2721);return 0xffee;
},
0xaa2=>{
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!80);
g.cycles+=6;g.call(2728);return 0xffee;
},
0xaa9=>{
g.cycles+=3;return 0xaaf;
},
0xaac=>{
g.cycles+=6;g.call(2734);return 0x1a26;
},
0xaaf=>{
g.cycles+=3;g.a=g.nz(g.state[137]);
g.cycles+=6;return g.resume();
},
0xb98=>{
g.cycles+=2;g.x=g.nz(248);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=6;g.call(2974);return 0x1a26;
},
0xb9f=>{
g.cycles+=2;g.a=g.nz(172);
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=6;g.call(2983);return 0xfff4;
},
0xba8=>{
g.cycles+=3;g.state[118]=g.x;
g.cycles+=3;g.state[119]=g.y;
g.cycles+=2;g.x=g.nz(220);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(2994);return 0x1a26;
},
0xbb3=>{
g.cycles+=3;g.a=g.nz(g.state[100]);
g.cycles+=6;g.call(2999);return 0xbf0;
},
0xbb8=>{
g.cycles+=2;g.x=g.nz(233);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(3006);return 0x1a26;
},
0xbbf=>{
g.cycles+=3;g.a=g.nz(g.state[99]);
g.cycles+=6;g.call(3011);return 0xbf0;
},
0xbc4=>{
g.cycles+=2;g.x=g.nz(248);
g.cycles+=2;g.y=g.nz(10);
g.cycles+=6;g.call(3018);return 0x1a26;
},
0xbcb=>{
g.cycles+=3;g.a=g.nz(g.state[98]);
g.cycles+=6;g.call(3023);return 0xbf0;
},
0xbd0=>{
g.cycles+=2;g.x=g.nz(7);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=6;g.call(3030);return 0x1a26;
},
0xbd7=>{
g.cycles+=3;g.a=g.nz(g.state[97]);
g.cycles+=6;g.call(3035);return 0xbf0;
},
0xbdc=>{
g.cycles+=2;g.x=g.nz(23);
g.cycles+=2;g.y=g.nz(11);
g.cycles+=6;g.call(3042);return 0x1a26;
},
0xbe3=>{
g.cycles+=3;g.a=g.nz(g.state[101]);
g.cycles+=6;g.call(3047);return 0xbf0;
},
0xbe8=>{
g.cycles+=2;g.x=g.nz(9);
g.cycles+=2;g.y=g.nz(12);
g.cycles+=6;g.call(3054);return 0x1a26;
},
0xbef=>{
g.cycles+=6;return g.resume();
},
0xbf0=>{
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=3;g.state[136]=g.a;
g.cycles+=3;return 0x9dc;
},
0xc38=>{
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=3;g.a=g.nz(g.a|g.state[71]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0c3f;}
g.cycles+=6;return g.resume();
},
0xc3f=>{
g.cycles+=3;g.a=g.nz(g.state[56]);
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x0c46;}
g.cycles+=6;return g.resume();
},
0xc46=>{
g.cycles+=3;g.a=g.nz(g.state[73]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0c4f;}
g.cycles+=2;g.a=g.nz(100);
g.cycles+=3;return 0xc8b;
},
0xc4f=>{
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0c58;}
g.cycles+=2;g.a=g.nz(150);
g.cycles+=3;return 0xc8b;
},
0xc58=>{
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0c76;}
g.cycles+=3;g.a=g.nz(g.state[74]);
g.cycles+=2;g.compare(g.a,11);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x0c6c;}
g.cycles+=2;g.a=g.nz(190);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[74]);
g.cycles+=3;g.add(!g.state[74]);
g.cycles+=3;return 0xc8b;
},
0xc6c=>{
g.cycles+=2;g.a=g.nz(150);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[74]);
g.cycles+=3;g.add(g.state[74]);
g.cycles+=3;return 0xc8b;
},
0xc76=>{
g.cycles+=2;g.compare(g.a,3);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0c84;}
g.cycles+=2;g.a=g.nz(110);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[74]);
g.cycles+=3;g.add(!g.state[74]);
g.cycles+=3;return 0xc8b;
},
0xc84=>{
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x0c89;}
g.cycles+=6;return g.resume();
},
0xc89=>{
g.cycles+=2;g.a=g.nz(100);
0xc8b},
0xc8b=>{
g.cycles+=4;g.state[3228]=g.a;
g.cycles+=2;g.x=g.nz(152);
g.cycles+=2;g.y=g.nz(12);
g.cycles+=2;g.a=g.nz(7);
g.cycles+=6;g.call(3222);return 0xfff1;
},
0xc97=>{
g.cycles+=6;return g.resume();
},
0x1902=>{
g.cycles+=3;g.a=g.nz(g.state[115]);
g.cycles+=3;g.state[129]=g.a;
g.cycles+=2;g.y=g.nz(0);
g.cycles+=3;g.a=g.nz(g.state[122]);
g.cycles+=3;g.state[135]=g.a;
g.cycles+=2;g.x=g.nz(0);
g.cycles+=6;g.a=g.nz(g.state[g.ptr(118+g.x as usize)]);
g.cycles+=3;g.state[132]=g.a;
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[131]=g.a;
g.cycles+=3;g.a=g.nz(g.state[127]);
g.cycles+=3;g.x=g.nz(g.state[129]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1920;}
0x191c},
0x191c=>{
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x191c;}
0x1920},
0x1920=>{
g.cycles+=3;g.state[130]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[129]);
g.cycles+=3;g.state[129]=g.a;
g.cycles+=2;g.x=g.nz(0);
0x192b},
0x192b=>{
g.cycles+=5;g.state[132]=g.shift(g.state[132],false,false);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1935;}
g.cycles+=5+u64::from((g.ptr(112)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(112)+g.y as usize]);
g.cycles+=3;g.a=g.nz(g.a^g.state[130]);
g.cycles+=6;g.store(g.ptr(112)+g.y as usize,g.a);
0x1935},
0x1935=>{
g.cycles+=5;g.state[131]=g.nz(g.state[131].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x194b;}
g.cycles+=5;g.state[118]=g.nz(g.state[118].wrapping_add(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x193f;}
g.cycles+=5;g.state[119]=g.nz(g.state[119].wrapping_add(1));
0x193f},
0x193f=>{
g.cycles+=5;g.state[135]=g.nz(g.state[135].wrapping_sub(1));
g.cycles+=2;if g.z {g.cycles+=1;return 0x1961;}
g.cycles+=6;g.a=g.nz(g.state[g.ptr(118+g.x as usize)]);
g.cycles+=3;g.state[132]=g.a;
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[131]=g.a;
0x194b},
0x194b=>{
g.cycles+=5;g.state[130]=g.shift(g.state[130],true,false);
g.cycles+=5;g.state[129]=g.nz(g.state[129].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x192b;}
g.cycles+=2;g.a=g.nz(g.y);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(8);
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=3;g.a=g.nz(g.state[127]);
g.cycles+=3;g.state[130]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[129]=g.a;
g.cycles+=3;return 0x192b;
},
0x1961=>{
g.cycles+=5;g.state[120]=g.nz(g.state[120].wrapping_sub(1));
g.cycles+=2;if g.z {g.cycles+=1;return 0x196b;}
g.cycles+=6;g.call(6503);return 0x196c;
},
0x1968=>{
g.cycles+=3;return 0x1902;
},
0x196b=>{
g.cycles+=6;return g.resume();
},
0x196c=>{
g.cycles+=5;g.state[114]=g.nz(g.state[114].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[114]);
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1977;}
g.cycles+=5;g.state[112]=g.nz(g.state[112].wrapping_add(1));
g.cycles+=6;return g.resume();
},
0x1977=>{
g.cycles+=3;g.state[114]=g.a;
g.cycles+=2;g.c=false;
g.cycles+=3;g.a=g.nz(g.state[112]);
g.cycles+=2;g.add(121);
g.cycles+=3;g.state[112]=g.a;
g.cycles+=3;g.a=g.nz(g.state[113]);
g.cycles+=2;g.add(2);
g.cycles+=3;g.state[113]=g.a;
g.cycles+=6;return g.resume();
},
0x1987=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[113]=g.a;
g.cycles+=3;g.state[116]=g.a;
g.cycles+=2;g.a=g.nz(g.y);
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=2;g.a=g.nz(g.a&248);
g.cycles+=3;g.state[112]=g.a;
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[113]=g.shift(g.state[113],false,true);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[113]=g.shift(g.state[113],false,true);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[112]);
g.cycles+=3;g.state[112]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.add(g.state[113]);
g.cycles+=3;g.state[113]=g.a;
g.cycles+=5;g.state[112]=g.shift(g.state[112],false,false);
g.cycles+=5;g.state[113]=g.shift(g.state[113],false,true);
g.cycles+=5;g.state[112]=g.shift(g.state[112],false,false);
g.cycles+=5;g.state[113]=g.shift(g.state[113],false,true);
g.cycles+=5;g.state[112]=g.shift(g.state[112],false,false);
g.cycles+=5;g.state[113]=g.shift(g.state[113],false,true);
g.cycles+=5;g.state[112]=g.shift(g.state[112],false,false);
g.cycles+=5;g.state[113]=g.shift(g.state[113],false,true);
g.cycles+=2;g.a=g.nz(g.y);
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=3;g.state[114]=g.a;
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[112]);
g.cycles+=3;g.state[112]=g.a;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=3;g.state[115]=g.a;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.nz(g.a&254);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[116]=g.shift(g.state[116],false,true);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[116]=g.shift(g.state[116],false,true);
g.cycles+=3;g.add(g.state[112]);
g.cycles+=3;g.state[112]=g.a;
g.cycles+=3;g.a=g.nz(g.state[116]);
g.cycles+=3;g.add(g.state[113]);
g.cycles+=2;g.add(48);
g.cycles+=3;g.state[113]=g.a;
g.cycles+=6;return g.resume();
},
0x19db=>{
g.cycles+=2;g.y=g.nz(0);
g.cycles+=3;g.state[119]=g.y;
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[119]=g.shift(g.state[119],false,true);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[119]=g.shift(g.state[119],false,true);
g.cycles+=2;g.add(0);
g.cycles+=3;g.state[118]=g.a;
g.cycles+=3;g.a=g.nz(g.state[119]);
g.cycles+=2;g.add(17);
g.cycles+=3;g.state[119]=g.a;
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=3;g.state[121]=g.a;
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(7);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=3;g.state[122]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=3;g.state[120]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=3;g.state[118]=g.x;
g.cycles+=3;g.state[119]=g.a;
g.cycles+=6;return g.resume();
},
0x1a0c=>{
g.cycles+=3;g.push(g.a);
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.c=false;
g.cycles+=2;g.a=g.shift(g.a,false,true);
g.cycles+=2;g.a=g.shift(g.a,false,true);
g.cycles+=2;g.a=g.shift(g.a,false,true);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.a=g.nz(g.y);
g.cycles+=2;g.c=true;
g.cycles+=2;g.a=g.shift(g.a,false,true);
g.cycles+=2;g.c=true;
g.cycles+=2;g.a=g.shift(g.a,false,true);
g.cycles+=2;g.c=true;
g.cycles+=2;g.a=g.shift(g.a,false,true);
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=6;g.call(6685);return 0x1987;
},
0x1a1e=>{
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=6;g.call(6689);return 0x19db;
},
0x1a22=>{
g.cycles+=6;g.call(6692);return 0x1902;
},
0x1a25=>{
g.cycles+=6;return g.resume();
},
0x1a26=>{
g.cycles+=3;g.state[112]=g.x;
g.cycles+=3;g.state[113]=g.y;
g.cycles+=2;g.y=g.nz(0);
g.cycles+=5+u64::from((g.ptr(112)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(112)+g.y as usize]);
g.cycles+=3;g.state[117]=g.a;
0x1a30},
0x1a30=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(112)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(112)+g.y as usize]);
g.cycles+=6;g.call(6709);return 0xffee;
},
0x1a36=>{
g.cycles+=3;g.compare(g.y,g.state[117]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1a30;}
g.cycles+=6;return g.resume();
},
0x1a3b=>{
g.cycles+=2;g.x=g.nz(171);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(6723);return 0xfff4;
},
0x1a44=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1a6e;}
0x1a48},
0x1a48=>{
g.cycles+=2;g.x=g.nz(171);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(6736);return 0xfff4;
},
0x1a51=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1a67;}
g.cycles+=2;g.x=g.nz(143);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(6749);return 0xfff4;
},
0x1a5e=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1a67;}
g.cycles+=2;g.a=g.nz(128);
g.cycles+=3;g.state[96]=g.a;
g.cycles+=6;return g.resume();
},
0x1a67=>{
g.cycles+=6;g.call(6761);return 0x1a6e;
},
0x1a6a=>{
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1a48;}
0x1a6e},
0x1a6e=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[96]=g.a;
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[128]=g.a;
g.cycles+=3;g.x=g.nz(g.state[97]);
g.cycles+=6;g.call(6778);return 0x1a90;
},
0x1a7b=>{
g.cycles+=3;g.x=g.nz(g.state[98]);
g.cycles+=6;g.call(6783);return 0x1a90;
},
0x1a80=>{
g.cycles+=3;g.x=g.nz(g.state[99]);
g.cycles+=6;g.call(6788);return 0x1a90;
},
0x1a85=>{
g.cycles+=3;g.x=g.nz(g.state[100]);
g.cycles+=6;g.call(6793);return 0x1a90;
},
0x1a8a=>{
g.cycles+=3;g.x=g.nz(g.state[101]);
g.cycles+=6;g.call(6798);return 0x1a90;
},
0x1a8f=>{
g.cycles+=6;return g.resume();
},
0x1a90=>{
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(6806);return 0xfff4;
},
0x1a97=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1aa1;}
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=3;g.a=g.nz(g.a|g.state[128]);
g.cycles+=3;g.state[96]=g.a;
0x1aa1},
0x1aa1=>{
g.cycles+=5;g.state[128]=g.shift(g.state[128],false,false);
g.cycles+=6;return g.resume();
},
0x1aa4=>{
g.cycles+=3;g.a=g.nz(g.state[102]);
g.cycles+=2;g.a=g.nz(g.a&72);
g.cycles+=2;g.add(56);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[105]=g.shift(g.state[105],false,true);
g.cycles+=5;g.state[104]=g.shift(g.state[104],false,true);
g.cycles+=5;g.state[103]=g.shift(g.state[103],false,true);
g.cycles+=5;g.state[102]=g.shift(g.state[102],false,true);
g.cycles+=6;return g.resume();
},
0x1ab5=>{
g.cycles+=2;g.y=g.nz(8);
g.cycles+=3;g.state[127]=g.y;
g.cycles+=4;g.y=g.nz(g.state[(40u8.wrapping_add(g.x)) as usize]);
g.cycles+=2;g.c=false;
g.cycles+=4;g.add(g.state[(40u8.wrapping_add(g.x)) as usize]);
g.cycles+=2;g.compare(g.x,3);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1ac4;}
g.cycles+=5;g.state[62]=g.nz(g.state[62].wrapping_add(1));
0x1ac4},
0x1ac4=>{
g.cycles+=2;g.compare(g.a,10);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1ad6;}
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!10);
g.cycles+=4;g.state[(40u8.wrapping_add(g.x)) as usize]=g.a;
g.cycles+=6;g.call(6863);return 0x1ad8;
},
0x1ad0=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1ab5;}
g.cycles+=6;return g.resume();
},
0x1ad6=>{
g.cycles+=4;g.state[(40u8.wrapping_add(g.x)) as usize]=g.a;
0x1ad8},
0x1ad8=>{
g.cycles+=2;g.compare(g.x,2);
g.cycles+=2;if g.c {g.cycles+=1;return 0x1add;}
g.cycles+=6;return g.resume();
},
0x1add=>{
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;g.state[141]=g.x;
g.cycles+=3;g.state[142]=g.y;
g.cycles+=3;g.a=g.nz(g.state[63]);
g.cycles+=2;g.c=false;
0x1ae6},
0x1ae6=>{
g.cycles+=2;g.add(5);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1ae6;}
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=3;g.a=g.nz(g.state[142]);
g.cycles+=2;g.y=g.nz(247);
g.cycles+=6;g.call(6900);return 0x1b01;
},
0x1af5=>{
g.cycles+=3;g.a=g.nz(g.state[140]);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=2;g.y=g.nz(247);
g.cycles+=6;g.call(6909);return 0x1b01;
},
0x1afe=>{
g.cycles+=3;g.x=g.nz(g.state[141]);
g.cycles+=6;return g.resume();
},
0x1b01=>{
g.cycles+=3;g.push(g.a);
g.cycles+=6;g.call(6916);return 0x1987;
},
0x1b05=>{
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(31);
g.cycles+=6;g.call(6923);return 0x19db;
},
0x1b0c=>{
g.cycles+=6;g.call(6926);return 0x1902;
},
0x1b0f=>{
g.cycles+=6;return g.resume();
},
0x1b10=>{
g.cycles+=2;g.a=g.nz(3);
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(0);
g.cycles+=6;g.call(6936);return 0xfff1;
},
0x1b19=>{
g.cycles+=3;g.a=g.nz(g.state[1]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1b23;}
g.cycles+=3;g.a=g.nz(g.state[0]);
g.cycles+=2;g.compare(g.a,3);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1b10;}
0x1b23},
0x1b23=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[0]=g.a;
g.cycles+=3;g.state[1]=g.a;
g.cycles+=2;g.a=g.nz(4);
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(0);
g.cycles+=6;g.call(6961);return 0xfff1;
},
0x1b32=>{
g.cycles+=6;return g.resume();
},
0x1b33=>{
g.cycles+=2;g.a=g.nz(16);
g.cycles+=6;g.call(6967);return 0xffee;
},
0x1b38=>{
g.cycles+=6;g.call(6970);return 0x1cc3;
},
0x1b3b=>{
g.cycles+=3;g.a=g.nz(g.state[92]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=4+u64::from((3264&255)+g.y as usize>255);g.a=g.nz(g.state[3264+g.y as usize]);
g.cycles+=3;g.state[81]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=4+u64::from((3264&255)+g.y as usize>255);g.a=g.nz(g.state[3264+g.y as usize]);
g.cycles+=3;g.state[82]=g.a;
g.cycles+=2;g.y=g.nz(0);
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[83]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[84]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[85]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[86]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[87]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.x=g.nz(g.a);
0x1b67},
0x1b67=>{
g.cycles+=5;g.state[1536+g.x as usize]=g.a;
g.cycles+=5;g.state[1792+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1b67;}
g.cycles+=2;g.a=g.nz(10);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=3;g.a=g.nz(g.state[83]);
g.cycles+=3;g.state[138]=g.a;
g.cycles+=3;g.state[137]=g.y;
0x1b7a},
0x1b7a=>{
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[140]);
g.cycles+=3;g.state[141]=g.a;
g.cycles+=3;g.state[137]=g.y;
0x1b90},
0x1b90=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.y=g.nz(g.state[139]);
g.cycles+=3;g.x=g.nz(g.state[140]);
g.cycles+=6;g.call(7064);return 0x23e0;
},
0x1b99=>{
g.cycles+=3;g.x=g.nz(g.state[140]);
g.cycles+=6;g.call(7069);return 0x1a0c;
},
0x1b9e=>{
g.cycles+=5;g.state[140]=g.nz(g.state[140].wrapping_add(1));
g.cycles+=5;g.state[141]=g.nz(g.state[141].wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1b90;}
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1b7a;}
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=3;g.a=g.nz(g.state[84]);
g.cycles+=3;g.state[138]=g.a;
0x1bb0},
0x1bb0=>{
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[140]);
g.cycles+=3;g.state[141]=g.a;
g.cycles+=3;g.state[137]=g.y;
0x1bc6},
0x1bc6=>{
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7116);return 0x23c8;
},
0x1bcd=>{
g.cycles+=2;if g.z {g.cycles+=1;return 0x1bde;}
g.cycles+=2;g.x=g.nz(10);
g.cycles+=3;g.state[127]=g.x;
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=6;g.call(7127);return 0x1a0c;
},
0x1bd8=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=2;g.x=g.nz(8);
g.cycles+=3;g.state[127]=g.x;
0x1bde},
0x1bde=>{
g.cycles+=2;g.a=g.nz(g.a|2);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7142);return 0x23e0;
},
0x1be7=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7151);return 0x1a0c;
},
0x1bf0=>{
g.cycles+=5;g.state[140]=g.nz(g.state[140].wrapping_add(1));
g.cycles+=5;g.state[141]=g.nz(g.state[141].wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1bc6;}
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1bb0;}
g.cycles+=3;g.a=g.nz(g.state[85]);
g.cycles+=2;if g.z {g.cycles+=2;return 0x1c0a;}
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[137]=g.y;
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.state[88]=g.a;
0x1c0a},
0x1c0a=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[138]=g.a;
g.cycles+=3;g.state[57]=g.a;
g.cycles+=3;g.a=g.nz(g.state[78]);
g.cycles+=3;g.state[136]=g.a;
0x1c18},
0x1c18=>{
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;g.state[137]=g.y;
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1296&255)+g.x as usize>255);g.a=g.nz(g.state[1296+g.x as usize]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1c47;}
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.add(4);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7227);return 0x23e0;
},
0x1c3c=>{
g.cycles+=2;g.a=g.nz(3);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7236);return 0x1a0c;
},
0x1c45=>{
g.cycles+=5;g.state[57]=g.nz(g.state[57].wrapping_add(1));
0x1c47},
0x1c47=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_add(1));
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=2;g.compare(g.a,12);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1c18;}
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[138]=g.a;
g.cycles+=3;g.a=g.nz(g.state[78]);
g.cycles+=3;g.state[136]=g.a;
0x1c5d},
0x1c5d=>{
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;g.state[137]=g.y;
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1312&255)+g.x as usize>255);g.a=g.nz(g.state[1312+g.x as usize]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1c8a;}
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.add(8);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7296);return 0x23e0;
},
0x1c81=>{
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(7305);return 0x1a0c;
},
0x1c8a=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_add(1));
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=3;g.compare(g.a,g.state[86]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1c5d;}
g.cycles+=2;g.a=g.nz(32);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(220);
g.cycles+=6;g.call(7326);return 0x1987;
},
0x1c9f=>{
g.cycles+=2;g.x=g.nz(19);
g.cycles+=3;g.a=g.nz(g.state[53]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1ca6;}
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
0x1ca6},
0x1ca6=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=6;g.call(7337);return 0x19db;
},
0x1caa=>{
g.cycles+=6;g.call(7340);return 0x1902;
},
0x1cad=>{
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.x=g.nz(0);
0x1cb1},
0x1cb1=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=5;g.state[1034+g.x as usize]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(81)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(81)+g.y as usize]);
g.cycles+=5;g.state[1039+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.compare(g.x,5);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1cb1;}
g.cycles+=6;return g.resume();
},
0x1cc3=>{
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(248);
g.cycles+=6;g.call(7373);return 0x1987;
},
0x1cce=>{
g.cycles+=2;g.a=g.nz(41);
g.cycles+=6;g.call(7378);return 0x19db;
},
0x1cd3=>{
g.cycles+=6;g.call(7381);return 0x1902;
},
0x1cd6=>{
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.c=false;
0x1cdb},
0x1cdb=>{
g.cycles+=2;g.add(34);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1cdb;}
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!7);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.y=g.nz(248);
g.cycles+=6;g.call(7400);return 0x1987;
},
0x1ce9=>{
g.cycles+=2;g.a=g.nz(42);
g.cycles+=6;g.call(7405);return 0x19db;
},
0x1cee=>{
g.cycles+=6;g.call(7408);return 0x1902;
},
0x1cf1=>{
g.cycles+=2;g.x=g.nz(0);
g.cycles+=3;g.state[136]=g.x;
0x1cf5},
0x1cf5=>{
g.cycles+=6;g.call(7415);return 0x1def;
},
0x1cf8=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_add(1));
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=3;g.compare(g.x,g.state[94]);
g.cycles+=2;if !g.c {g.cycles+=2;return 0x1cf5;}
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(232);
g.cycles+=6;g.call(7434);return 0x1987;
},
0x1d0b=>{
g.cycles+=2;g.a=g.nz(43);
g.cycles+=6;g.call(7439);return 0x19db;
},
0x1d10=>{
g.cycles+=6;g.call(7442);return 0x1902;
},
0x1d13=>{
g.cycles+=2;g.x=g.nz(27);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7449);return 0x1987;
},
0x1d1a=>{
g.cycles+=3;g.a=g.nz(g.state[93]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(32);
g.cycles+=6;g.call(7457);return 0x19db;
},
0x1d22=>{
g.cycles+=6;g.call(7460);return 0x1902;
},
0x1d25=>{
g.cycles+=2;g.x=g.nz(36);
g.cycles+=2;g.y=g.nz(232);
g.cycles+=6;g.call(7467);return 0x1987;
},
0x1d2c=>{
g.cycles+=2;g.a=g.nz(44);
g.cycles+=6;g.call(7472);return 0x19db;
},
0x1d31=>{
g.cycles+=6;g.call(7475);return 0x1902;
},
0x1d34=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;g.x=g.nz(g.state[80]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=3;g.state[141]=g.x;
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=2;g.x=g.nz(0);
0x1d43},
0x1d43=>{
g.cycles+=2;g.compare(g.a,10);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1d4e;}
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!10);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=3;return 0x1d43;
},
0x1d4e=>{
g.cycles+=3;g.state[141]=g.a;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.x=g.nz(0);
0x1d53},
0x1d53=>{
g.cycles+=2;g.compare(g.a,10);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1d5e;}
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!10);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=3;return 0x1d53;
},
0x1d5e=>{
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;g.state[139]=g.x;
g.cycles+=3;g.a=g.nz(g.state[139]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1d6d;}
g.cycles+=2;g.x=g.nz(59);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7532);return 0x1b01;
},
0x1d6d=>{
g.cycles+=3;g.a=g.nz(g.state[140]);
g.cycles+=2;g.x=g.nz(64);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7541);return 0x1b01;
},
0x1d76=>{
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=2;g.x=g.nz(69);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7550);return 0x1b01;
},
0x1d7f=>{
g.cycles+=2;g.x=g.nz(78);
g.cycles+=2;g.y=g.nz(232);
g.cycles+=6;g.call(7557);return 0x1987;
},
0x1d86=>{
g.cycles+=2;g.a=g.nz(45);
g.cycles+=6;g.call(7562);return 0x19db;
},
0x1d8b=>{
g.cycles+=6;g.call(7565);return 0x1902;
},
0x1d8e=>{
g.cycles+=3;g.a=g.nz(g.state[58]);
g.cycles+=2;g.x=g.nz(102);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7574);return 0x1b01;
},
0x1d97=>{
g.cycles+=3;g.a=g.nz(g.state[59]);
g.cycles+=2;g.x=g.nz(107);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7583);return 0x1b01;
},
0x1da0=>{
g.cycles+=3;g.a=g.nz(g.state[60]);
g.cycles+=2;g.x=g.nz(112);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7592);return 0x1b01;
},
0x1da9=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.x=g.nz(117);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7601);return 0x1b01;
},
0x1db2=>{
g.cycles+=2;g.x=g.nz(126);
g.cycles+=2;g.y=g.nz(232);
g.cycles+=6;g.call(7608);return 0x1987;
},
0x1db9=>{
g.cycles+=2;g.a=g.nz(46);
g.cycles+=6;g.call(7613);return 0x19db;
},
0x1dbe=>{
g.cycles+=6;g.call(7616);return 0x1902;
},
0x1dc1=>{
g.cycles+=3;g.a=g.nz(g.state[77]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1dca;}
g.cycles+=2;g.a=g.nz(8);
0x1dca},
0x1dca=>{
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(9);
g.cycles+=3;g.state[29]=g.a;
g.cycles+=2;g.x=g.nz(145);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7639);return 0x1b01;
},
0x1dd8=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[30]=g.a;
g.cycles+=2;g.x=g.nz(150);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7650);return 0x1b01;
},
0x1de3=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[31]=g.a;
g.cycles+=2;g.x=g.nz(155);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(7661);return 0x1b01;
},
0x1dee=>{
g.cycles+=6;return g.resume();
},
0x1def=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.c=false;
0x1df2},
0x1df2=>{
g.cycles+=2;g.add(34);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1df2;}
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!7);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=3;g.a=g.nz(g.state[136]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=3;g.state[141]=g.x;
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=3;g.state[140]=g.x;
g.cycles+=2;g.a=g.nz(6);
g.cycles+=3;g.state[142]=g.a;
0x1e16},
0x1e16=>{
g.cycles+=3;g.x=g.nz(g.state[141]);
g.cycles+=4+u64::from((1280&255)+g.x as usize>255);g.a=g.nz(g.state[1280+g.x as usize]);
g.cycles+=3;g.x=g.nz(g.state[140]);
g.cycles+=2;g.y=g.nz(247);
g.cycles+=6;g.call(7713);return 0x1b01;
},
0x1e22=>{
g.cycles+=3;g.a=g.nz(g.state[140]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(5);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=5;g.state[141]=g.nz(g.state[141].wrapping_add(1));
g.cycles+=5;g.state[142]=g.nz(g.state[142].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1e16;}
g.cycles+=2;g.a=g.nz(32);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4;g.a=g.nz(g.state[(32u8.wrapping_add(g.x)) as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1e62;}
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1e3f;}
g.cycles+=2;g.a=g.nz(8);
0x1e3f},
0x1e3f=>{
g.cycles+=3;g.state[142]=g.a;
g.cycles+=3;g.a=g.nz(g.state[139]);
g.cycles+=3;g.state[140]=g.a;
0x1e45},
0x1e45=>{
g.cycles+=3;g.x=g.nz(g.state[140]);
g.cycles+=2;g.y=g.nz(238);
g.cycles+=6;g.call(7755);return 0x1987;
},
0x1e4c=>{
g.cycles+=2;g.a=g.nz(47);
g.cycles+=6;g.call(7760);return 0x19db;
},
0x1e51=>{
g.cycles+=6;g.call(7763);return 0x1902;
},
0x1e54=>{
g.cycles+=5;g.state[142]=g.nz(g.state[142].wrapping_sub(1));
g.cycles+=2;if g.z {g.cycles+=1;return 0x1e62;}
g.cycles+=3;g.a=g.nz(g.state[140]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(4);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;return 0x1e45;
},
0x1e62=>{
g.cycles+=6;return g.resume();
},
0x1e63=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1e70;}
g.cycles+=5;g.state[70]=g.nz(g.state[70].wrapping_add(1));
0x1e70},
0x1e70=>{
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1e75;}
g.cycles+=5;g.state[70]=g.nz(g.state[70].wrapping_sub(1));
0x1e75},
0x1e75=>{
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1e7a;}
g.cycles+=5;g.state[71]=g.nz(g.state[71].wrapping_sub(1));
0x1e7a},
0x1e7a=>{
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1e7f;}
g.cycles+=5;g.state[71]=g.nz(g.state[71].wrapping_add(1));
0x1e7f},
0x1e7f=>{
g.cycles+=5;g.state[71]=g.shift(g.state[71],false,false);
g.cycles+=3;g.a=g.nz(g.state[73]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1e9b;}
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1e8c;}
g.cycles+=3;return 0x1f81;
},
0x1e8c=>{
g.cycles+=2;if g.c {g.cycles+=1;return 0x1e91;}
g.cycles+=3;return 0x1f22;
},
0x1e91=>{
g.cycles+=2;g.compare(g.a,3);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1e98;}
g.cycles+=3;return 0x20e3;
},
0x1e98=>{
g.cycles+=3;return 0x213e;
},
0x1e9b=>{
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=2;g.a=g.nz(g.a&16);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1ea4;}
g.cycles+=3;return 0x20d0;
},
0x1ea4=>{
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1ed8;}
g.cycles+=3;g.x=g.nz(g.state[68]);
g.cycles+=2;g.compare(g.x,3);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1ed8;}
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;if g.n {g.cycles+=1;return 0x1ec1;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(7866);return 0x23c8;
},
0x1ebb=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1ed8;}
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1ecd;}
0x1ec1},
0x1ec1=>{
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(7880);return 0x23c8;
},
0x1ec9=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1ed8;}
0x1ecd},
0x1ecd=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;return 0x1f19;
},
0x1ed8=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;g.a=g.nz(g.state[68]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[70]);
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=2;g.compare(g.a,0);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x1ee8;}
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
0x1ee8},
0x1ee8=>{
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if g.n {g.cycles+=1;return 0x1eed;}
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
0x1eed},
0x1eed=>{
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(7922);return 0x23c8;
},
0x1ef3=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if !g.z {g.cycles+=2;return 0x1f10;}
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=2;g.x=g.nz(255);
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[68]);
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if g.c {g.cycles+=1;return 0x1f08;}
g.cycles+=2;g.x=g.nz(1);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
0x1f08},
0x1f08=>{
g.cycles+=3;g.state[75]=g.x;
g.cycles+=3;g.state[74]=g.y;
g.cycles+=2;g.a=g.nz(3);
g.cycles+=3;g.state[73]=g.a;
0x1f10},
0x1f10=>{
g.cycles+=6;g.call(7954);return 0x2276;
},
0x1f13=>{
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1f19;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[70]=g.a;
0x1f19},
0x1f19=>{
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1f1f;}
g.cycles+=3;g.state[76]=g.a;
0x1f1f},
0x1f1f=>{
g.cycles+=3;return 0x217b;
},
0x1f22=>{
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=2;g.a=g.nz(g.a&16);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1f2b;}
g.cycles+=3;return 0x20d0;
},
0x1f2b=>{
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1f4a;}
g.cycles+=3;g.x=g.nz(g.state[69]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1f4a;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(7994);return 0x23c8;
},
0x1f3b=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1f4a;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;return 0x1f7a;
},
0x1f4a=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1f7a;}
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1f7a;}
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;if g.n {g.cycles+=1;return 0x1f6c;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(8034);return 0x23c8;
},
0x1f63=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1f7a;}
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;return 0x1f7a;
},
0x1f6c=>{
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(8051);return 0x23c8;
},
0x1f74=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1f7a;}
g.cycles+=3;g.state[71]=g.a;
0x1f7a},
0x1f7a=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[76]=g.a;
g.cycles+=3;return 0x217b;
},
0x1f81=>{
g.cycles+=3;g.a=g.nz(g.state[75]);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=3;g.state[137]=g.a;
g.cycles+=3;g.a=g.nz(g.state[74]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.compare(g.a,6);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1f93;}
g.cycles+=2;g.a=g.nz(6);
0x1f93},
0x1f93=>{
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(2);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=5;g.state[74]=g.nz(g.state[74].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[65]);
g.cycles+=2;g.compare(g.a,220);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1fad;}
g.cycles+=2;g.a=g.nz(255);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=2;g.a=g.nz(12);
g.cycles+=3;g.state[74]=g.a;
g.cycles+=3;return 0x2062;
},
0x1fad=>{
g.cycles+=3;g.a=g.nz(g.state[68]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[70]);
g.cycles+=2;g.compare(g.a,3);
g.cycles+=2;if !g.z {g.cycles+=2;return 0x2016;}
g.cycles+=3;g.a=g.nz(g.state[137]);
g.cycles+=2;if g.z {g.cycles+=2;return 0x2016;}
g.cycles+=2;if g.n {g.cycles+=1;return 0x1fed;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(8131);return 0x23c8;
},
0x1fc4=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x1fdb;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x1fd4;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
0x1fd4},
0x1fd4=>{
g.cycles+=6;g.call(8150);return 0x23c8;
},
0x1fd7=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=2;return 0x2016;}
0x1fdb},
0x1fdb=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x1fea;}
g.cycles+=5;g.state[71]=g.nz(g.state[71].wrapping_add(1));
0x1fea},
0x1fea=>{
g.cycles+=3;return 0x20cd;
},
0x1fed=>{
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=6;g.call(8179);return 0x23c8;
},
0x1ff4=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=2;return 0x2016;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(8191);return 0x23c8;
},
0x2000=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2016;}
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2013;}
g.cycles+=5;g.state[71]=g.nz(g.state[71].wrapping_sub(1));
0x2013},
0x2013=>{
g.cycles+=3;return 0x20cd;
},
0x2016=>{
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[69]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2039;}
g.cycles+=2;if !g.n {g.cycles+=1;return 0x204c;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(8230);return 0x23c8;
},
0x2027=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2062;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[69]);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;return 0x2062;
},
0x2039=>{
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(8256);return 0x23c8;
},
0x2041=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2062;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;return 0x2062;
},
0x204c=>{
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2062;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=6;g.call(8278);return 0x23c8;
},
0x2057=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2062;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;return 0x2062;
},
0x2062=>{
g.cycles+=3;g.a=g.nz(g.state[85]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x20bf;}
g.cycles+=3;g.a=g.nz(g.state[88]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!1);
g.cycles+=3;g.compare(g.a,g.state[64]);
g.cycles+=2;if g.c {g.cycles+=1;return 0x20bf;}
g.cycles+=2;g.add(10);
g.cycles+=3;g.compare(g.a,g.state[64]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x20bf;}
g.cycles+=3;g.a=g.nz(g.state[65]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!17);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.add(!2);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=3;g.a=g.nz(g.state[89]);
g.cycles+=3;g.compare(g.a,g.state[139]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x208f;}
g.cycles+=2;if g.c {g.cycles+=1;return 0x2099;}
g.cycles+=3;g.compare(g.a,g.state[140]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2099;}
0x208f},
0x208f=>{
g.cycles+=3;g.x=g.nz(g.state[91]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2096;}
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(1);
0x2096},
0x2096=>{
g.cycles+=3;return 0x20ac;
},
0x2099=>{
g.cycles+=3;g.a=g.nz(g.state[90]);
g.cycles+=3;g.compare(g.a,g.state[139]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x20a5;}
g.cycles+=2;if g.c {g.cycles+=1;return 0x20bf;}
g.cycles+=3;g.compare(g.a,g.state[140]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x20bf;}
0x20a5},
0x20a5=>{
g.cycles+=3;g.x=g.nz(g.state[91]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x20ac;}
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(1);
0x20ac},
0x20ac=>{
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[139]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(1);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[74]=g.a;
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;return 0x20cd;
},
0x20bf=>{
g.cycles+=6;g.call(8385);return 0x2276;
},
0x20c2=>{
g.cycles+=2;if !g.c {g.cycles+=1;return 0x20cd;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[70]);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=3;g.state[75]=g.a;
0x20cd},
0x20cd=>{
g.cycles+=3;return 0x217b;
},
0x20d0=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[74]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=3;g.state[75]=g.a;
g.cycles+=2;if g.z {g.cycles+=1;return 0x20e0;}
g.cycles+=3;g.state[76]=g.a;
0x20e0},
0x20e0=>{
g.cycles+=3;return 0x1f81;
},
0x20e3=>{
g.cycles+=5;g.state[74]=g.nz(g.state[74].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[74]);
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if g.c {g.cycles+=1;return 0x20f6;}
g.cycles+=3;g.a=g.nz(g.state[75]);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=2;g.a=g.nz(255);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;return 0x2108;
},
0x20f6=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[70]=g.a;
g.cycles+=3;g.a=g.nz(g.state[74]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2104;}
g.cycles+=2;g.a=g.nz(3);
0x2104},
0x2104=>{
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=3;g.state[71]=g.a;
0x2108},
0x2108=>{
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[69]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x212b;}
g.cycles+=2;if !g.n {g.cycles+=1;return 0x213b;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(8472);return 0x23c8;
},
0x2119=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x213b;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[73]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[69]);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;return 0x213b;
},
0x212b=>{
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(8498);return 0x23c8;
},
0x2133=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x213b;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[73]=g.a;
0x213b},
0x213b=>{
g.cycles+=3;return 0x217b;
},
0x213e=>{
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=2;g.a=g.nz(g.a&16);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2147;}
g.cycles+=3;return 0x20d0;
},
0x2147=>{
g.cycles+=3;g.a=g.nz(g.state[88]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!1);
g.cycles+=3;g.compare(g.a,g.state[64]);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2156;}
g.cycles+=2;g.add(10);
g.cycles+=3;g.compare(g.a,g.state[64]);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2160;}
0x2156},
0x2156=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[74]=g.a;
g.cycles+=3;g.state[75]=g.a;
g.cycles+=2;g.a=g.nz(3);
g.cycles+=3;g.state[73]=g.a;
0x2160},
0x2160=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[71]=g.a;
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x216a;}
g.cycles+=3;g.state[76]=g.a;
0x216a},
0x216a=>{
g.cycles+=6;g.call(8556);return 0x2276;
},
0x216d=>{
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2173;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[70]=g.a;
0x2173},
0x2173=>{
g.cycles+=3;g.a=g.nz(g.state[65]);
g.cycles+=2;g.compare(g.a,220);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x217b;}
g.cycles+=5;g.state[79]=g.nz(g.state[79].wrapping_add(1));
0x217b},
0x217b=>{
g.cycles+=3;g.a=g.nz(g.state[72]);
g.cycles+=6;g.call(8575);return 0x2324;
},
0x2180=>{
g.cycles+=3;g.a=g.nz(g.state[64]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[70]);
g.cycles+=3;g.state[64]=g.a;
g.cycles+=3;g.a=g.nz(g.state[68]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[70]);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2190;}
g.cycles+=5;g.state[66]=g.nz(g.state[66].wrapping_sub(1));
0x2190},
0x2190=>{
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if g.n {g.cycles+=1;return 0x2196;}
g.cycles+=5;g.state[66]=g.nz(g.state[66].wrapping_add(1));
0x2196},
0x2196=>{
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=3;g.state[68]=g.a;
g.cycles+=3;g.a=g.nz(g.state[65]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=3;g.state[65]=g.a;
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x21aa;}
g.cycles+=5;g.state[67]=g.nz(g.state[67].wrapping_sub(1));
0x21aa},
0x21aa=>{
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if g.n {g.cycles+=1;return 0x21b0;}
g.cycles+=5;g.state[67]=g.nz(g.state[67].wrapping_add(1));
0x21b0},
0x21b0=>{
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=3;g.state[69]=g.a;
g.cycles+=2;g.x=g.nz(6);
g.cycles+=3;g.a=g.nz(g.state[76]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x21c6;}
g.cycles+=2;if !g.n {g.cycles+=1;return 0x21be;}
g.cycles+=2;g.x=g.nz(9);
0x21be},
0x21be=>{
g.cycles+=3;g.state[136]=g.x;
g.cycles+=3;g.a=g.nz(g.state[68]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=3;return 0x21cd;
},
0x21c6=>{
g.cycles+=2;g.a=g.nz(12);
g.cycles+=3;g.state[136]=g.a;
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
0x21cd},
0x21cd=>{
g.cycles+=2;g.x=g.nz(2);
g.cycles+=3;g.state[137]=g.x;
g.cycles+=3;g.z=g.a&g.state[137]==0;g.n=g.state[137]>=128;
g.cycles+=2;if g.z {g.cycles+=1;return 0x21d8;}
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;g.a=g.shift(g.a,false,false);
0x21d8},
0x21d8=>{
g.cycles+=3;g.x=g.nz(g.state[73]);
g.cycles+=2;g.compare(g.x,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x21e7;}
g.cycles+=3;g.x=g.nz(g.state[71]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x21ed;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;return 0x21ed;
},
0x21e7=>{
g.cycles+=3;g.x=g.nz(g.state[70]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x21ed;}
g.cycles+=2;g.a=g.nz(0);
0x21ed},
0x21ed=>{
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[136]);
g.cycles+=3;g.state[72]=g.a;
g.cycles+=6;g.call(8692);return 0x2324;
},
0x21f5=>{
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if !g.c {g.cycles+=2;return 0x2200;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
0x2200},
0x2200=>{
g.cycles+=3;g.state[137]=g.y;
g.cycles+=6;g.call(8708);return 0x23c8;
},
0x2205=>{
g.cycles+=3;g.state[136]=g.a;
g.cycles+=2;g.a=g.nz(g.a&12);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2275;}
g.cycles+=2;g.a=g.nz(g.a&8);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2248;}
g.cycles+=5;g.state[57]=g.nz(g.state[57].wrapping_sub(1));
g.cycles+=2;g.a=g.nz(6);
g.cycles+=4;g.state[3244]=g.a;
g.cycles+=2;g.x=g.nz(168);
g.cycles+=2;g.y=g.nz(12);
g.cycles+=2;g.a=g.nz(7);
g.cycles+=6;g.call(8734);return 0xfff1;
},
0x221f=>{
g.cycles+=3;g.a=g.nz(g.state[136]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[78]);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=7;g.state[1296+g.x as usize]=g.nz(g.state[1296+g.x as usize].wrapping_sub(1));
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=6;g.call(8754);return 0x22fe;
},
0x2233=>{
g.cycles+=3;g.a=g.nz(g.state[80]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(1);
g.cycles+=2;g.compare(g.a,10);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2240;}
g.cycles+=2;g.a=g.nz(10);
0x2240},
0x2240=>{
g.cycles+=2;g.x=g.nz(5);
g.cycles+=6;g.call(8772);return 0x1ab5;
},
0x2245=>{
g.cycles+=3;return 0x2275;
},
0x2248=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=4;g.state[3244]=g.a;
g.cycles+=2;g.x=g.nz(168);
g.cycles+=2;g.y=g.nz(12);
g.cycles+=2;g.a=g.nz(7);
g.cycles+=6;g.call(8789);return 0xfff1;
},
0x2256=>{
g.cycles+=3;g.a=g.nz(g.state[136]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[78]);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=7;g.state[1312+g.x as usize]=g.nz(g.state[1312+g.x as usize].wrapping_sub(1));
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=6;g.call(8809);return 0x2311;
},
0x226a=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=2;g.x=g.nz(6);
g.cycles+=6;g.call(8816);return 0x1ab5;
},
0x2271=>{
g.cycles+=2;g.a=g.nz(20);
g.cycles+=3;g.state[28]=g.a;
0x2275},
0x2275=>{
g.cycles+=6;return g.resume();
},
0x2276=>{
g.cycles+=3;g.a=g.nz(g.state[70]);
g.cycles+=2;if g.n {g.cycles+=1;return 0x227e;}
g.cycles+=2;if !g.z {g.cycles+=1;return 0x22bd;}
g.cycles+=2;g.c=false;
g.cycles+=6;return g.resume();
},
0x227e=>{
g.cycles+=3;g.a=g.nz(g.state[64]);
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x22fc;}
g.cycles+=3;g.a=g.nz(g.state[68]);
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if g.c {g.cycles+=1;return 0x22fa;}
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x22fa;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x22a5;}
g.cycles+=2;if !g.n {g.cycles+=1;return 0x22a4;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=3;return 0x22a5;
},
0x22a4=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
0x22a5},
0x22a5=>{
g.cycles+=6;g.call(8871);return 0x23c8;
},
0x22a8=>{
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x22fc;}
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x22fa;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(8886);return 0x23c8;
},
0x22b7=>{
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x22fc;}
g.cycles+=2;if !g.z {g.cycles+=1;return 0x22fa;}
0x22bd},
0x22bd=>{
g.cycles+=3;g.a=g.nz(g.state[64]);
g.cycles+=2;g.compare(g.a,152);
g.cycles+=2;if g.c {g.cycles+=1;return 0x22fc;}
g.cycles+=3;g.a=g.nz(g.state[68]);
g.cycles+=2;g.compare(g.a,5);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x22fa;}
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x22fa;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=3;g.y=g.nz(g.state[67]);
g.cycles+=3;g.a=g.nz(g.state[69]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[71]);
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x22e4;}
g.cycles+=2;if !g.n {g.cycles+=1;return 0x22e3;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=3;return 0x22e4;
},
0x22e3=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
0x22e4},
0x22e4=>{
g.cycles+=6;g.call(8934);return 0x23c8;
},
0x22e7=>{
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x22fc;}
g.cycles+=3;g.a=g.nz(g.state[71]);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x22fa;}
g.cycles+=3;g.x=g.nz(g.state[66]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(8949);return 0x23c8;
},
0x22f6=>{
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x22fc;}
0x22fa},
0x22fa=>{
g.cycles+=2;g.c=false;
g.cycles+=6;return g.resume();
},
0x22fc=>{
g.cycles+=2;g.c=true;
g.cycles+=6;return g.resume();
},
0x22fe=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=3;g.push(g.a);
g.cycles+=2;g.a=g.nz(0);
g.cycles+=6;g.call(8964);return 0x23e0;
},
0x2305=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.a=g.nz(3);
g.cycles+=6;g.call(8975);return 0x1a0c;
},
0x2310=>{
g.cycles+=6;return g.resume();
},
0x2311=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=3;g.push(g.a);
g.cycles+=2;g.a=g.nz(0);
g.cycles+=6;g.call(8983);return 0x23e0;
},
0x2318=>{
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.a=g.nz(4);
g.cycles+=6;g.call(8994);return 0x1a0c;
},
0x2323=>{
g.cycles+=6;return g.resume();
},
0x2324=>{
g.cycles+=2;g.x=g.nz(32);
g.cycles+=3;g.state[127]=g.x;
g.cycles+=6;g.call(9002);return 0x19db;
},
0x232b=>{
g.cycles+=3;g.x=g.nz(g.state[64]);
g.cycles+=3;g.y=g.nz(g.state[65]);
g.cycles+=6;g.call(9009);return 0x1987;
},
0x2332=>{
g.cycles+=6;g.call(9012);return 0x1902;
},
0x2335=>{
g.cycles+=6;return g.resume();
},
0x2336=>{
g.cycles+=2;g.x=g.nz(32);
g.cycles+=3;g.state[127]=g.x;
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(15);
g.cycles+=6;g.call(9023);return 0x19db;
},
0x2340=>{
g.cycles+=3;g.x=g.nz(g.state[48]);
g.cycles+=3;g.y=g.nz(g.state[49]);
g.cycles+=6;g.call(9030);return 0x1987;
},
0x2347=>{
g.cycles+=6;g.call(9033);return 0x1902;
},
0x234a=>{
g.cycles+=6;return g.resume();
},
0x234b=>{
g.cycles+=2;g.x=g.nz(128);
g.cycles+=3;g.state[127]=g.x;
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1049&255)+g.x as usize>255);g.a=g.nz(g.state[1049+g.x as usize]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(21);
g.cycles+=3;g.push(g.a);
g.cycles+=6;g.call(9050);return 0x19db;
},
0x235b=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1024&255)+g.x as usize>255);g.a=g.nz(g.state[1024+g.x as usize]);
g.cycles+=4+u64::from((1029&255)+g.x as usize>255);g.y=g.nz(g.state[1029+g.x as usize]);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=2;g.compare(g.a,29);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x236d;}
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.add(!8);
g.cycles+=2;g.x=g.nz(g.a);
0x236d},
0x236d=>{
g.cycles+=6;g.call(9071);return 0x1987;
},
0x2370=>{
g.cycles+=6;g.call(9074);return 0x1902;
},
0x2373=>{
g.cycles+=6;return g.resume();
},
0x2374=>{
g.cycles+=3;g.a=g.nz(g.state[85]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x23c7;}
g.cycles+=3;g.y=g.nz(g.state[89]);
g.cycles+=3;g.a=g.nz(g.state[91]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2380;}
g.cycles+=3;g.y=g.nz(g.state[90]);
0x2380},
0x2380=>{
g.cycles+=3;g.state[137]=g.y;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(9098);return 0x19db;
},
0x238b=>{
g.cycles+=3;g.x=g.nz(g.state[88]);
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=6;g.call(9105);return 0x1987;
},
0x2392=>{
g.cycles+=6;g.call(9108);return 0x1902;
},
0x2395=>{
g.cycles+=5;g.state[137]=g.nz(g.state[137].wrapping_add(1));
g.cycles+=5;g.state[137]=g.nz(g.state[137].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[137]);
g.cycles+=2;g.compare(g.a,224);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x23a3;}
g.cycles+=2;g.a=g.nz(6);
g.cycles+=3;g.state[137]=g.a;
0x23a3},
0x23a3=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(9127);return 0x19db;
},
0x23a8=>{
g.cycles+=3;g.x=g.nz(g.state[88]);
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=6;g.call(9134);return 0x1987;
},
0x23af=>{
g.cycles+=6;g.call(9137);return 0x1902;
},
0x23b2=>{
g.cycles+=3;g.a=g.nz(g.state[91]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x23bd;}
g.cycles+=3;g.a=g.nz(g.state[137]);
g.cycles+=3;g.state[90]=g.a;
g.cycles+=3;return 0x23c1;
},
0x23bd=>{
g.cycles+=3;g.a=g.nz(g.state[137]);
g.cycles+=3;g.state[89]=g.a;
0x23c1},
0x23c1=>{
g.cycles+=3;g.a=g.nz(g.state[91]);
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=3;g.state[91]=g.a;
0x23c7},
0x23c7=>{
g.cycles+=6;return g.resume();
},
0x23c8=>{
g.cycles+=2;g.compare(g.y,25);
g.cycles+=2;if g.c {g.cycles+=1;return 0x23dd;}
g.cycles+=2;g.compare(g.x,20);
g.cycles+=2;if g.c {g.cycles+=1;return 0x23dd;}
g.cycles+=6;g.call(9170);return 0x23ed;
},
0x23d3=>{
g.cycles+=2;if g.c {g.cycles+=1;return 0x23d9;}
g.cycles+=4+u64::from((1536&255)+g.x as usize>255);g.a=g.nz(g.state[1536+g.x as usize]);
g.cycles+=6;return g.resume();
},
0x23d9=>{
g.cycles+=4+u64::from((1792&255)+g.x as usize>255);g.a=g.nz(g.state[1792+g.x as usize]);
g.cycles+=6;return g.resume();
},
0x23dd=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=6;return g.resume();
},
0x23e0=>{
g.cycles+=6;g.call(9186);return 0x23ed;
},
0x23e3=>{
g.cycles+=2;if g.c {g.cycles+=1;return 0x23e9;}
g.cycles+=5;g.state[1536+g.x as usize]=g.a;
g.cycles+=6;return g.resume();
},
0x23e9=>{
g.cycles+=5;g.state[1792+g.x as usize]=g.a;
g.cycles+=6;return g.resume();
},
0x23ed=>{
g.cycles+=3;g.push(g.a);
g.cycles+=3;g.state[142]=g.y;
g.cycles+=2;g.a=g.nz(g.y);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.add(g.state[142]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.push(g.c as u8 | (g.z as u8)<<1 | (g.n as u8)<<7);
g.cycles+=2;g.c=false;
g.cycles+=3;g.state[142]=g.a;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=3;g.add(g.state[142]);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2404;}
g.cycles+=4;let b=g.pop();g.c=b&1!=0;g.z=b&2!=0;g.n=b>=128;
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=6;return g.resume();
},
0x2404=>{
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=6;return g.resume();
},
0x2407=>{
g.cycles+=5;g.state[56]=g.nz(g.state[56].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[56]);
g.cycles+=2;g.compare(g.a,8);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2416;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[56]=g.a;
g.cycles+=3;return 0x2420;
},
0x2416=>{
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x241d;}
g.cycles+=3;return 0x269d;
},
0x241d=>{
g.cycles+=3;return 0x24b5;
},
0x2420=>{
g.cycles+=3;g.a=g.nz(g.state[52]);
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=3;g.a=g.nz(g.state[53]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2494;}
g.cycles+=3;g.a=g.nz(g.state[48]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(4);
g.cycles+=3;g.compare(g.a,g.state[64]);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2444;}
g.cycles+=5;g.state[50]=g.nz(g.state[50].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[50]);
g.cycles+=2;g.compare(g.a,6);
g.cycles+=2;if g.n {g.cycles+=1;return 0x243d;}
g.cycles+=5;g.state[50]=g.nz(g.state[50].wrapping_sub(1));
0x243d},
0x243d=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=3;return 0x2452;
},
0x2444=>{
g.cycles+=5;g.state[50]=g.nz(g.state[50].wrapping_sub(1));
g.cycles+=3;g.a=g.nz(g.state[50]);
g.cycles+=2;g.compare(g.a,251);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x244e;}
g.cycles+=5;g.state[50]=g.nz(g.state[50].wrapping_add(1));
0x244e},
0x244e=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[139]=g.a;
0x2452},
0x2452=>{
g.cycles+=3;g.a=g.nz(g.state[65]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(4);
g.cycles+=3;g.compare(g.a,g.state[49]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2468;}
g.cycles+=5;g.state[51]=g.nz(g.state[51].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[51]);
g.cycles+=2;g.compare(g.a,6);
g.cycles+=2;if g.n {g.cycles+=1;return 0x2465;}
g.cycles+=5;g.state[51]=g.nz(g.state[51].wrapping_sub(1));
0x2465},
0x2465=>{
g.cycles+=3;return 0x2472;
},
0x2468=>{
g.cycles+=5;g.state[51]=g.nz(g.state[51].wrapping_sub(1));
g.cycles+=3;g.a=g.nz(g.state[51]);
g.cycles+=2;g.compare(g.a,251);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2472;}
g.cycles+=5;g.state[51]=g.nz(g.state[51].wrapping_add(1));
0x2472},
0x2472=>{
g.cycles+=3;g.a=g.nz(g.state[49]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[51]);
g.cycles+=2;g.compare(g.a,40);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2483;}
g.cycles+=3;g.a=g.nz(g.state[51]);
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=3;g.state[51]=g.a;
g.cycles+=5;g.state[51]=g.nz(g.state[51].wrapping_add(1));
0x2483},
0x2483=>{
g.cycles+=3;g.a=g.nz(g.state[48]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[50]);
g.cycles+=2;g.compare(g.a,144);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2494;}
g.cycles+=3;g.a=g.nz(g.state[50]);
g.cycles+=2;g.a=g.nz(g.a^255);
g.cycles+=3;g.state[50]=g.a;
g.cycles+=5;g.state[50]=g.nz(g.state[50].wrapping_add(1));
0x2494},
0x2494=>{
g.cycles+=3;g.a=g.nz(g.state[52]);
g.cycles+=6;g.call(9368);return 0x2336;
},
0x2499=>{
g.cycles+=3;g.a=g.nz(g.state[48]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[50]);
g.cycles+=3;g.state[48]=g.a;
g.cycles+=3;g.a=g.nz(g.state[49]);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[51]);
g.cycles+=3;g.state[49]=g.a;
g.cycles+=3;g.a=g.nz(g.state[52]);
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;g.a=g.nz(g.a^1);
g.cycles+=3;g.a=g.nz(g.a|g.state[139]);
g.cycles+=3;g.state[52]=g.a;
g.cycles+=6;g.call(9395);return 0x2336;
},
0x24b4=>{
g.cycles+=6;return g.resume();
},
0x24b5=>{
g.cycles+=5;g.state[54]=g.nz(g.state[54].wrapping_sub(1));
g.cycles+=3;g.x=g.nz(g.state[54]);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x24bf;}
g.cycles+=3;g.x=g.nz(g.state[55]);
g.cycles+=3;g.state[54]=g.x;
0x24bf},
0x24bf=>{
g.cycles+=3;g.compare(g.x,g.state[87]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x24c4;}
g.cycles+=6;return g.resume();
},
0x24c4=>{
g.cycles+=3;g.state[136]=g.x;
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x24d0;}
g.cycles+=3;return 0x25ef;
},
0x24d0=>{
g.cycles+=2;if !g.c {g.cycles+=1;return 0x24d5;}
g.cycles+=3;return 0x25b6;
},
0x24d5=>{
g.cycles+=4+u64::from((1034&255)+g.x as usize>255);g.a=g.nz(g.state[1034+g.x as usize]);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=4+u64::from((1039&255)+g.x as usize>255);g.a=g.nz(g.state[1039+g.x as usize]);
g.cycles+=3;g.state[140]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[141]=g.a;
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(9451);return 0x23c8;
},
0x24ec=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x24f2;}
g.cycles+=3;g.state[141]=g.a;
0x24f2},
0x24f2=>{
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(9466);return 0x23c8;
},
0x24fb=>{
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=2;return 0x2505;}
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.a=g.nz(g.a|g.state[141]);
g.cycles+=3;g.state[141]=g.a;
0x2505},
0x2505=>{
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=6;g.call(9484);return 0x23c8;
},
0x250d=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2517;}
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.a=g.nz(g.a|g.state[141]);
g.cycles+=3;g.state[141]=g.a;
0x2517},
0x2517=>{
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=6;g.call(9503);return 0x23c8;
},
0x2520=>{
g.cycles+=2;g.a=g.nz(g.a&2);
g.cycles+=2;if g.z {g.cycles+=1;return 0x252a;}
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;g.a=g.nz(g.a|g.state[141]);
g.cycles+=3;g.state[141]=g.a;
0x252a},
0x252a=>{
g.cycles+=6;g.call(9516);return 0x25a9;
},
0x252d=>{
g.cycles+=2;g.compare(g.x,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x253b;}
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=5;g.state[1054+g.x as usize]=g.a;
g.cycles+=3;return 0x257b;
},
0x253b=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1054&255)+g.x as usize>255);g.a=g.nz(g.state[1054+g.x as usize]);
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2549;}
g.cycles+=2;g.a=g.nz(g.a^252);
g.cycles+=3;return 0x254b;
},
0x2549=>{
g.cycles+=2;g.a=g.nz(g.a^243);
0x254b},
0x254b=>{
g.cycles+=3;g.a=g.nz(g.a&g.state[141]);
g.cycles+=3;g.state[141]=g.a;
g.cycles+=6;g.call(9553);return 0x25a9;
},
0x2552=>{
g.cycles+=2;g.compare(g.x,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2560;}
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=5;g.state[1054+g.x as usize]=g.a;
g.cycles+=3;return 0x257b;
},
0x2560=>{
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=3;g.state[142]=g.a;
0x2564},
0x2564=>{
g.cycles+=6;g.call(9574);return 0x1aa4;
},
0x2567=>{
g.cycles+=3;g.a=g.nz(g.state[102]);
g.cycles+=3;g.a=g.nz(g.a&g.state[142]);
g.cycles+=3;g.state[141]=g.a;
g.cycles+=6;g.call(9583);return 0x25a9;
},
0x2570=>{
g.cycles+=2;g.compare(g.x,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2564;}
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=3;g.a=g.nz(g.state[141]);
g.cycles+=5;g.state[1054+g.x as usize]=g.a;
0x257b},
0x257b=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1054&255)+g.x as usize>255);g.a=g.nz(g.state[1054+g.x as usize]);
g.cycles+=2;g.a=g.nz(g.a&3);
g.cycles+=2;if g.z {g.cycles+=1;return 0x25ef;}
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2593;}
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=6;g.call(9615);return 0x23c8;
},
0x2590=>{
g.cycles+=3;return 0x259b;
},
0x2593=>{
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=6;g.call(9626);return 0x23c8;
},
0x259b=>{
g.cycles+=2;g.a=g.nz(g.a&8);
g.cycles+=2;if g.z {g.cycles+=1;return 0x25ef;}
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=2;g.a=g.nz(2);
g.cycles+=5;g.state[1044+g.x as usize]=g.a;
g.cycles+=3;return 0x25ef;
},
0x25a9=>{
g.cycles+=2;g.x=g.nz(0);
g.cycles+=3;g.a=g.nz(g.state[141]);
0x25ad},
0x25ad=>{
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x25b1;}
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
0x25b1},
0x25b1=>{
g.cycles+=2;g.compare(g.a,0);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x25ad;}
g.cycles+=6;return g.resume();
},
0x25b6=>{
g.cycles+=2;g.compare(g.a,4);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x25ef;}
g.cycles+=4+u64::from((1054&255)+g.x as usize>255);g.a=g.nz(g.state[1054+g.x as usize]);
g.cycles+=4+u64::from((1034&255)+g.x as usize>255);g.y=g.nz(g.state[1034+g.x as usize]);
g.cycles+=3;g.state[139]=g.y;
g.cycles+=4+u64::from((1039&255)+g.x as usize>255);g.y=g.nz(g.state[1039+g.x as usize]);
g.cycles+=3;g.state[140]=g.y;
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;g.a=g.nz(g.a&1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x25d0;}
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
0x25d0},
0x25d0=>{
g.cycles+=3;g.state[141]=g.x;
g.cycles+=6;g.call(9684);return 0x23c8;
},
0x25d5=>{
g.cycles+=3;g.state[137]=g.a;
g.cycles+=2;g.a=g.nz(g.a&8);
g.cycles+=2;if g.z {g.cycles+=1;return 0x25ef;}
g.cycles+=3;g.a=g.nz(g.state[137]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.c=false;
g.cycles+=3;g.add(g.state[78]);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=7;g.state[1312+g.x as usize]=g.nz(g.state[1312+g.x as usize].wrapping_sub(1));
g.cycles+=3;g.x=g.nz(g.state[141]);
g.cycles+=3;g.y=g.nz(g.state[140]);
g.cycles+=6;g.call(9710);return 0x2311;
},
0x25ef=>{
g.cycles+=6;g.call(9713);return 0x234b;
},
0x25f2=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;g.compare(g.a,2);
g.cycles+=2;if g.c {g.cycles+=2;return 0x2675;}
g.cycles+=4+u64::from((1054&255)+g.x as usize>255);g.a=g.nz(g.state[1054+g.x as usize]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2633;}
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2649;}
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;if g.c {g.cycles+=1;return 0x261d;}
g.cycles+=4+u64::from((1029&255)+g.x as usize>255);g.a=g.nz(g.state[1029+g.x as usize]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!4);
g.cycles+=5;g.state[1029+g.x as usize]=g.a;
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2618;}
g.cycles+=7;g.state[1039+g.x as usize]=g.nz(g.state[1039+g.x as usize].wrapping_sub(1));
0x2618},
0x2618=>{
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;return 0x265f;
},
0x261d=>{
g.cycles+=4+u64::from((1029&255)+g.x as usize>255);g.a=g.nz(g.state[1029+g.x as usize]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(4);
g.cycles+=5;g.state[1029+g.x as usize]=g.a;
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x262e;}
g.cycles+=7;g.state[1039+g.x as usize]=g.nz(g.state[1039+g.x as usize].wrapping_add(1));
0x262e},
0x262e=>{
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;return 0x265f;
},
0x2633=>{
g.cycles+=4+u64::from((1024&255)+g.x as usize>255);g.a=g.nz(g.state[1024+g.x as usize]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!4);
g.cycles+=5;g.state[1024+g.x as usize]=g.a;
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2644;}
g.cycles+=7;g.state[1034+g.x as usize]=g.nz(g.state[1034+g.x as usize].wrapping_sub(1));
0x2644},
0x2644=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;return 0x265f;
},
0x2649=>{
g.cycles+=4+u64::from((1024&255)+g.x as usize>255);g.a=g.nz(g.state[1024+g.x as usize]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(4);
g.cycles+=5;g.state[1024+g.x as usize]=g.a;
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x265a;}
g.cycles+=7;g.state[1034+g.x as usize]=g.nz(g.state[1034+g.x as usize].wrapping_add(1));
0x265a},
0x265a=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;return 0x265f;
},
0x265f=>{
g.cycles+=5;g.state[1049+g.x as usize]=g.a;
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;g.a=g.nz(g.a^1);
g.cycles+=5;g.state[1044+g.x as usize]=g.a;
g.cycles+=2;g.c=false;
g.cycles+=4+u64::from((1049&255)+g.x as usize>255);g.add(g.state[1049+g.x as usize]);
g.cycles+=5;g.state[1049+g.x as usize]=g.a;
g.cycles+=6;g.call(9843);return 0x234b;
},
0x2674=>{
g.cycles+=6;return g.resume();
},
0x2675=>{
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.a=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.nz(g.a&31);
g.cycles+=5;g.state[1044+g.x as usize]=g.a;
g.cycles+=2;if g.z {g.cycles+=1;return 0x2682;}
g.cycles+=2;g.a=g.nz(6);
0x2682},
0x2682=>{
g.cycles+=4+u64::from((1054&255)+g.x as usize>255);g.y=g.nz(g.state[1054+g.x as usize]);
g.cycles+=2;g.compare(g.y,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x268c;}
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(2);
0x268c},
0x268c=>{
g.cycles+=4+u64::from((1044&255)+g.x as usize>255);g.y=g.nz(g.state[1044+g.x as usize]);
g.cycles+=2;g.compare(g.y,8);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2696;}
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(1);
0x2696},
0x2696=>{
g.cycles+=5;g.state[1049+g.x as usize]=g.a;
g.cycles+=6;g.call(9883);return 0x234b;
},
0x269c=>{
g.cycles+=6;return g.resume();
},
0x269d=>{
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=3;g.a=g.nz(g.state[28]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x26a8;}
g.cycles+=5;g.state[28]=g.nz(g.state[28].wrapping_sub(1));
g.cycles+=6;return g.resume();
},
0x26a8=>{
g.cycles+=2;g.x=g.nz(2);
g.cycles+=3;g.state[136]=g.x;
0x26ac},
0x26ac=>{
g.cycles+=6;g.call(9902);return 0x2702;
},
0x26af=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=6;g.state[(29u8.wrapping_add(g.x)) as usize]=g.nz(g.state[(29u8.wrapping_add(g.x)) as usize].wrapping_sub(1));
g.cycles+=3;g.push(g.c as u8 | (g.z as u8)<<1 | (g.n as u8)<<7);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x26ba;}
g.cycles+=2;g.a=g.nz(9);
g.cycles+=4;g.state[(29u8.wrapping_add(g.x)) as usize]=g.a;
0x26ba},
0x26ba=>{
g.cycles+=6;g.call(9916);return 0x2702;
},
0x26bd=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_sub(1));
g.cycles+=4;let b=g.pop();g.c=b&1!=0;g.z=b&2!=0;g.n=b>=128;
g.cycles+=2;if g.n {g.cycles+=1;return 0x26ac;}
g.cycles+=2;g.c=false;
g.cycles+=3;g.a=g.nz(g.state[29]);
g.cycles+=3;g.add(g.state[30]);
g.cycles+=3;g.add(g.state[31]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x26ce;}
g.cycles+=5;g.state[79]=g.nz(g.state[79].wrapping_add(1));
g.cycles+=6;return g.resume();
},
0x26ce=>{
g.cycles+=3;g.a=g.nz(g.state[31]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x26d7;}
g.cycles+=2;g.compare(g.a,5);
g.cycles+=2;if g.z {g.cycles+=1;return 0x26d7;}
g.cycles+=6;return g.resume();
},
0x26d7=>{
g.cycles+=3;g.a=g.nz(g.state[61]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x26dc;}
g.cycles+=6;return g.resume();
},
0x26dc=>{
g.cycles+=2;g.x=g.nz(2);
g.cycles+=3;g.state[136]=g.x;
0x26e0},
0x26e0=>{
g.cycles+=6;g.call(9954);return 0x2715;
},
0x26e3=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=6;g.state[(58u8.wrapping_add(g.x)) as usize]=g.nz(g.state[(58u8.wrapping_add(g.x)) as usize].wrapping_sub(1));
g.cycles+=3;g.push(g.c as u8 | (g.z as u8)<<1 | (g.n as u8)<<7);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x26ee;}
g.cycles+=2;g.a=g.nz(9);
g.cycles+=4;g.state[(58u8.wrapping_add(g.x)) as usize]=g.a;
0x26ee},
0x26ee=>{
g.cycles+=6;g.call(9968);return 0x2715;
},
0x26f1=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_sub(1));
g.cycles+=4;let b=g.pop();g.c=b&1!=0;g.z=b&2!=0;g.n=b>=128;
g.cycles+=2;if g.n {g.cycles+=1;return 0x26e0;}
g.cycles+=2;g.c=false;
g.cycles+=3;g.a=g.nz(g.state[58]);
g.cycles+=3;g.add(g.state[59]);
g.cycles+=3;g.add(g.state[60]);
g.cycles+=2;if !g.z {g.cycles+=2;return 0x2701;}
g.cycles+=5;g.state[61]=g.nz(g.state[61].wrapping_add(1));
0x2701},
0x2701=>{
g.cycles+=6;return g.resume();
},
0x2702=>{
g.cycles+=3;g.a=g.nz(g.state[136]);
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.add(g.state[136]);
g.cycles+=2;g.add(145);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=4+u64::from((29&255)+g.y as usize>255);g.a=g.nz(g.state[29+g.y as usize]);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(10003);return 0x1b01;
},
0x2714=>{
g.cycles+=6;return g.resume();
},
0x2715=>{
g.cycles+=3;g.a=g.nz(g.state[136]);
g.cycles+=2;g.y=g.nz(g.a);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.add(g.state[136]);
g.cycles+=2;g.add(102);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=4+u64::from((58&255)+g.y as usize>255);g.a=g.nz(g.state[58+g.y as usize]);
g.cycles+=2;g.y=g.nz(231);
g.cycles+=6;g.call(10022);return 0x1b01;
},
0x2727=>{
g.cycles+=6;return g.resume();
},
0x2728=>{
g.cycles+=3;g.a=g.nz(g.state[87]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2758;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[138]=g.a;
0x2730},
0x2730=>{
g.cycles+=3;g.x=g.nz(g.state[138]);
g.cycles+=4+u64::from((1024&255)+g.x as usize>255);g.a=g.nz(g.state[1024+g.x as usize]);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[64]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(5);
g.cycles+=2;g.compare(g.a,11);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2750;}
g.cycles+=4+u64::from((1029&255)+g.x as usize>255);g.a=g.nz(g.state[1029+g.x as usize]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!1);
g.cycles+=3;g.add(!g.state[65]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(14);
g.cycles+=2;g.compare(g.a,29);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2750;}
g.cycles+=5;g.state[79]=g.nz(g.state[79].wrapping_add(1));
0x2750},
0x2750=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=3;g.compare(g.a,g.state[87]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2730;}
0x2758},
0x2758=>{
g.cycles+=3;g.a=g.nz(g.state[53]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x277b;}
g.cycles+=3;g.a=g.nz(g.state[48]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(4);
g.cycles+=2;g.c=true;
g.cycles+=3;g.add(!g.state[64]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(5);
g.cycles+=2;g.compare(g.a,11);
g.cycles+=2;if g.c {g.cycles+=1;return 0x277b;}
g.cycles+=3;g.a=g.nz(g.state[49]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!5);
g.cycles+=3;g.add(!g.state[65]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(14);
g.cycles+=2;g.compare(g.a,29);
g.cycles+=2;if g.c {g.cycles+=1;return 0x277b;}
g.cycles+=5;g.state[79]=g.nz(g.state[79].wrapping_add(1));
0x277b},
0x277b=>{
g.cycles+=6;return g.resume();
},
0x277c=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[119]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[119]=g.shift(g.state[119],false,true);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[119]=g.shift(g.state[119],false,true);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(48);
g.cycles+=3;g.state[118]=g.a;
g.cycles+=3;g.a=g.nz(g.state[119]);
g.cycles+=2;g.add(4);
g.cycles+=3;g.state[119]=g.a;
g.cycles+=6;return g.resume();
},
0x2796=>{
g.cycles+=2;g.a=g.nz(10);
g.cycles+=3;g.state[138]=g.a;
0x279a},
0x279a=>{
g.cycles+=3;g.x=g.nz(g.state[138]);
g.cycles+=6;g.call(10142);return 0x277c;
},
0x279f=>{
g.cycles+=2;g.y=g.nz(15);
g.cycles+=2;g.a=g.nz(32);
0x27a3},
0x27a3=>{
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;g.compare(g.y,10);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x27a3;}
g.cycles+=2;g.a=g.nz(70);
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;g.a=g.nz(38);
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;g.a=g.nz(65);
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;g.a=g.nz(0);
0x27bb},
0x27bb=>{
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x27bb;}
g.cycles+=2;g.a=g.nz(1);
g.cycles+=2;g.y=g.nz(4);
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x279a;}
g.cycles+=6;return g.resume();
},
0x27cb=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[138]=g.a;
0x27cf},
0x27cf=>{
g.cycles+=3;g.x=g.nz(g.state[138]);
g.cycles+=6;g.call(10195);return 0x277c;
},
0x27d4=>{
g.cycles+=2;g.y=g.nz(0);
0x27d6},
0x27d6=>{
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=4+u64::from((40&255)+g.y as usize>255);g.compare(g.a,g.state[40+g.y as usize]);
g.cycles+=2;if g.n {g.cycles+=1;return 0x27ed;}
g.cycles+=2;if !g.z {g.cycles+=1;return 0x27e4;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,8);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x27d6;}
0x27e4},
0x27e4=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=2;g.compare(g.a,11);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x27cf;}
g.cycles+=6;return g.resume();
},
0x27ed=>{
g.cycles+=6;g.call(10223);return 0x2806;
},
0x27f0=>{
g.cycles+=2;g.y=g.nz(7);
0x27f2},
0x27f2=>{
g.cycles+=4+u64::from((40&255)+g.y as usize>255);g.a=g.nz(g.state[40+g.y as usize]);
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x27f2;}
g.cycles+=2;g.y=g.nz(15);
g.cycles+=2;g.a=g.nz(32);
0x27fe},
0x27fe=>{
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;g.compare(g.y,7);
g.cycles+=2;if !g.z {g.cycles+=2;return 0x27fe;}
g.cycles+=6;return g.resume();
},
0x2806=>{
g.cycles+=2;g.a=g.nz(9);
g.cycles+=3;g.state[139]=g.a;
0x280a},
0x280a=>{
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=3;g.compare(g.x,g.state[138]);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2832;}
g.cycles+=6;g.call(10258);return 0x277c;
},
0x2813=>{
g.cycles+=2;g.y=g.nz(15);
0x2815},
0x2815=>{
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=5;g.state[48+g.y as usize]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2815;}
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=6;g.call(10274);return 0x277c;
},
0x2823=>{
g.cycles+=2;g.y=g.nz(15);
0x2825},
0x2825=>{
g.cycles+=4+u64::from((48&255)+g.y as usize>255);g.a=g.nz(g.state[48+g.y as usize]);
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2825;}
g.cycles+=5;g.state[139]=g.nz(g.state[139].wrapping_sub(1));
g.cycles+=3;return 0x280a;
},
0x2832=>{
g.cycles+=3;g.x=g.nz(g.state[138]);
g.cycles+=6;g.call(10294);return 0x277c;
},
0x2837=>{
g.cycles+=6;return g.resume();
},
0x2838=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[138]=g.a;
g.cycles+=2;g.x=g.nz(63);
g.cycles+=2;g.y=g.nz(41);
g.cycles+=6;g.call(10306);return 0x1a26;
},
0x2843=>{
g.cycles+=2;g.a=g.nz(192);
g.cycles+=4;g.state[10588]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=4;g.state[10589]=g.a;
0x284d},
0x284d=>{
g.cycles+=2;g.x=g.nz(87);
g.cycles+=2;g.y=g.nz(41);
g.cycles+=6;g.call(10323);return 0x1a26;
},
0x2854=>{
g.cycles+=2;g.a=g.nz(32);
g.cycles+=3;g.x=g.nz(g.state[138]);
g.cycles+=3;g.state[139]=g.x;
g.cycles+=2;g.compare(g.x,10);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2864;}
g.cycles+=2;g.a=g.nz(49);
g.cycles+=2;g.x=g.nz(0);
g.cycles+=3;g.state[139]=g.x;
0x2864},
0x2864=>{
g.cycles+=6;g.call(10342);return 0xffee;
},
0x2867=>{
g.cycles+=3;g.a=g.nz(g.state[139]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(48);
g.cycles+=6;g.call(10350);return 0xffee;
},
0x286f=>{
g.cycles+=3;g.x=g.nz(g.state[138]);
g.cycles+=6;g.call(10355);return 0x277c;
},
0x2874=>{
g.cycles+=2;g.y=g.nz(0);
g.cycles+=3;g.state[139]=g.y;
0x2878},
0x2878=>{
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2885;}
g.cycles+=3;g.x=g.nz(g.state[139]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2885;}
g.cycles+=2;g.a=g.nz(32);
g.cycles+=3;return 0x288a;
},
0x2885=>{
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(48);
g.cycles+=5;g.state[139]=g.nz(g.state[139].wrapping_add(1));
0x288a},
0x288a=>{
g.cycles+=6;g.call(10380);return 0xffee;
},
0x288d=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2878;}
g.cycles+=2;g.a=g.nz(32);
g.cycles+=6;g.call(10390);return 0xffee;
},
0x2897=>{
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=6;g.call(10395);return 0xffee;
},
0x289c=>{
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,16);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2897;}
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_add(1));
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=2;g.compare(g.a,11);
g.cycles+=2;if g.z {g.cycles+=1;return 0x28bd;}
g.cycles+=4;g.a=g.nz(g.state[10588]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!48);
g.cycles+=4;g.state[10588]=g.a;
g.cycles+=4;g.a=g.nz(g.state[10589]);
g.cycles+=2;g.add(!0);
g.cycles+=4;g.state[10589]=g.a;
g.cycles+=3;return 0x284d;
},
0x28bd=>{
g.cycles+=6;return g.resume();
},
0x28be=>{
g.cycles+=6;g.call(10432);return 0x27cb;
},
0x28c1=>{
g.cycles+=3;g.a=g.nz(g.state[138]);
g.cycles+=2;g.compare(g.a,11);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x28c8;}
g.cycles+=6;return g.resume();
},
0x28c8=>{
g.cycles+=3;g.state[136]=g.a;
g.cycles+=2;g.a=g.nz(192);
g.cycles+=4;g.state[10598]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=4;g.state[10599]=g.a;
g.cycles+=3;g.a=g.nz(g.state[136]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!1);
g.cycles+=2;if g.z {g.cycles+=1;return 0x28f0;}
g.cycles+=2;g.x=g.nz(g.a);
0x28dc},
0x28dc=>{
g.cycles+=4;g.a=g.nz(g.state[10598]);
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!48);
g.cycles+=4;g.state[10598]=g.a;
g.cycles+=4;g.a=g.nz(g.state[10599]);
g.cycles+=2;g.add(!0);
g.cycles+=4;g.state[10599]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x28dc;}
0x28f0},
0x28f0=>{
g.cycles+=2;g.x=g.nz(105);
g.cycles+=2;g.y=g.nz(41);
g.cycles+=6;g.call(10486);return 0x1a26;
},
0x28f7=>{
g.cycles+=3;g.a=g.nz(g.state[93]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(49);
g.cycles+=6;g.call(10494);return 0xffee;
},
0x28ff=>{
g.cycles+=6;g.call(10497);return 0x2838;
},
0x2902=>{
g.cycles+=2;g.x=g.nz(94);
g.cycles+=2;g.y=g.nz(41);
g.cycles+=6;g.call(10504);return 0x1a26;
},
0x2909=>{
g.cycles+=2;g.a=g.nz(4);
g.cycles+=2;g.x=g.nz(1);
g.cycles+=6;g.call(10511);return 0xfff4;
},
0x2910=>{
g.cycles+=2;g.a=g.nz(15);
g.cycles+=2;g.x=g.nz(1);
g.cycles+=6;g.call(10518);return 0xfff4;
},
0x2917=>{
g.cycles+=2;g.a=g.nz(229);
g.cycles+=2;g.x=g.nz(1);
g.cycles+=2;g.y=g.nz(0);
g.cycles+=6;g.call(10527);return 0xfff4;
},
0x2920=>{
g.cycles+=2;g.x=g.nz(157);
g.cycles+=2;g.y=g.nz(41);
g.cycles+=2;g.a=g.nz(0);
g.cycles+=6;g.call(10536);return 0xfff1;
},
0x2929=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=6;g.call(10541);return 0x277c;
},
0x292e=>{
g.cycles+=2;g.y=g.nz(8);
0x2930},
0x2930=>{
g.cycles+=4+u64::from((10650&255)+g.y as usize>255);g.a=g.nz(g.state[10650+g.y as usize]);
g.cycles+=2;g.compare(g.a,13);
g.cycles+=2;if g.z {g.cycles+=1;return 0x293e;}
g.cycles+=6;g.store(g.ptr(118)+g.y as usize,g.a);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,16);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2930;}
0x293e},
0x293e=>{
g.cycles+=6;return g.resume();
},
0x29ab=>{
g.cycles+=6;g.call(10669);return 0x2ad7;
},
0x29ae=>{
g.cycles+=6;g.call(10672);return 0x2c6f;
},
0x29b1=>{
g.cycles+=6;g.call(10675);return 0x2b8d;
},
0x29b4=>{
g.cycles+=2;g.x=g.nz(178);
g.cycles+=2;g.y=g.nz(42);
g.cycles+=6;g.call(10682);return 0x1a26;
},
0x29bb=>{
g.cycles+=2;g.x=g.nz(201);
g.cycles+=2;g.y=g.nz(42);
g.cycles+=6;g.call(10689);return 0x1a26;
},
0x29c2=>{
g.cycles+=3;g.a=g.nz(g.state[93]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(49);
g.cycles+=6;g.call(10697);return 0xffee;
},
0x29ca=>{
g.cycles+=2;g.a=g.nz(20);
g.cycles+=6;g.call(10702);return 0x2c5e;
},
0x29cf=>{
g.cycles+=6;g.call(10705);return 0x2dca;
},
0x29d2=>{
g.cycles+=6;g.call(10708);return 0x1b33;
},
0x29d5=>{
g.cycles+=6;g.call(10711);return 0x2e9c;
},
0x29d8=>{
g.cycles+=2;g.a=g.nz(124);
g.cycles+=6;g.call(10716);return 0xfff4;
},
0x29dd=>{
g.cycles+=6;g.call(10719);return 0x1a3b;
},
0x29e0=>{
g.cycles+=6;g.call(10722);return 0x1e63;
},
0x29e3=>{
g.cycles+=6;g.call(10725);return 0xc38;
},
0x29e6=>{
g.cycles+=6;g.call(10728);return 0x2374;
},
0x29e9=>{
g.cycles+=6;g.call(10731);return 0x2407;
},
0x29ec=>{
g.cycles+=6;g.call(10734);return 0x2f53;
},
0x29ef=>{
g.cycles+=6;g.call(10737);return 0x2728;
},
0x29f2=>{
g.cycles+=6;g.call(10740);return 0x1b10;
},
0x29f5=>{
g.cycles+=3;g.a=g.nz(g.state[79]);
g.cycles+=2;if !g.z {g.cycles+=2;return 0x2a3e;}
g.cycles+=3;g.a=g.nz(g.state[65]);
g.cycles+=2;g.compare(g.a,17);
g.cycles+=2;if !g.c {g.cycles+=2;return 0x2a3e;}
0x29ff},
0x29ff=>{
g.cycles+=3;g.a=g.nz(g.state[57]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2a0a;}
g.cycles+=3;g.a=g.nz(g.state[96]);
g.cycles+=2;if g.n {g.cycles+=2;return 0x29ae;}
g.cycles+=3;return 0x29dd;
},
0x2a0a=>{
g.cycles+=3;g.a=g.nz(g.state[61]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2a30;}
0x2a0e},
0x2a0e=>{
g.cycles+=2;g.a=g.nz(1);
g.cycles+=2;g.x=g.nz(6);
g.cycles+=6;g.call(10772);return 0x1ab5;
},
0x2a15=>{
g.cycles+=6;g.call(10775);return 0x26dc;
},
0x2a18=>{
g.cycles+=6;g.call(10778);return 0x2f53;
},
0x2a1b=>{
g.cycles+=3;g.a=g.nz(g.state[60]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2a23;}
g.cycles+=2;g.compare(g.a,5);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2a2c;}
0x2a23},
0x2a23=>{
g.cycles+=2;g.x=g.nz(176);
g.cycles+=2;g.y=g.nz(12);
g.cycles+=2;g.a=g.nz(7);
g.cycles+=6;g.call(10795);return 0xfff1;
},
0x2a2c=>{
g.cycles+=3;g.a=g.nz(g.state[61]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2a0e;}
0x2a30},
0x2a30=>{
g.cycles+=5;g.state[80]=g.nz(g.state[80].wrapping_add(1));
g.cycles+=6;g.call(10804);return 0x2e75;
},
0x2a35=>{
g.cycles+=6;g.call(10807);return 0x2e08;
},
0x2a38=>{
g.cycles+=6;g.call(10810);return 0x2e37;
},
0x2a3b=>{
g.cycles+=3;return 0x29cf;
},
0x2a3e=>{
g.cycles+=6;g.call(10816);return 0x2e75;
},
0x2a41=>{
g.cycles+=2;g.x=g.nz(176);
g.cycles+=2;g.y=g.nz(47);
g.cycles+=6;g.call(10823);return 0x2f86;
},
0x2a48=>{
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=6;g.state[(32u8.wrapping_add(g.x)) as usize]=g.nz(g.state[(32u8.wrapping_add(g.x)) as usize].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2a7a;}
g.cycles+=2;g.x=g.nz(148);
g.cycles+=2;g.y=g.nz(42);
g.cycles+=6;g.call(10836);return 0x1a26;
},
0x2a55=>{
g.cycles+=2;g.x=g.nz(201);
g.cycles+=2;g.y=g.nz(42);
g.cycles+=6;g.call(10843);return 0x1a26;
},
0x2a5c=>{
g.cycles+=3;g.a=g.nz(g.state[93]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(49);
g.cycles+=6;g.call(10851);return 0xffee;
},
0x2a64=>{
g.cycles+=2;g.a=g.nz(10);
g.cycles+=6;g.call(10856);return 0x2c5e;
},
0x2a69=>{
g.cycles+=2;g.a=g.nz(124);
g.cycles+=6;g.call(10861);return 0xfff4;
},
0x2a6e=>{
g.cycles+=6;g.call(10864);return 0x28be;
},
0x2a71=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(10869);return 0x2c5e;
},
0x2a76=>{
g.cycles+=5;g.state[95]=g.nz(g.state[95].wrapping_sub(1));
g.cycles+=2;if g.z {g.cycles+=1;return 0x2a91;}
0x2a7a},
0x2a7a=>{
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.nz(g.a&3);
g.cycles+=3;g.state[93]=g.a;
g.cycles+=3;g.compare(g.a,g.state[94]);
g.cycles+=2;if g.c {g.cycles+=1;return 0x2a7a;}
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=4;g.a=g.nz(g.state[(32u8.wrapping_add(g.x)) as usize]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2a7a;}
g.cycles+=6;g.call(10893);return 0x2e37;
},
0x2a8e=>{
g.cycles+=3;return 0x29b4;
},
0x2a91=>{
g.cycles+=3;return 0x29ae;
},
0x2ad7=>{
g.cycles+=2;g.a=g.nz(140);
g.cycles+=2;g.x=g.nz(12);
g.cycles+=2;g.y=g.nz(0);
g.cycles+=6;g.call(10975);return 0xfff4;
},
0x2ae0=>{
g.cycles+=2;g.x=g.nz(0);
0x2ae2},
0x2ae2=>{
g.cycles+=4+u64::from((12288&255)+g.x as usize>255);g.a=g.nz(g.state[12288+g.x as usize]);
g.cycles+=5;g.state[2304+g.x as usize]=g.a;
g.cycles+=4+u64::from((12544&255)+g.x as usize>255);g.a=g.nz(g.state[12544+g.x as usize]);
g.cycles+=5;g.state[2560+g.x as usize]=g.a;
g.cycles+=4+u64::from((12800&255)+g.x as usize>255);g.a=g.nz(g.state[12800+g.x as usize]);
g.cycles+=5;g.state[2816+g.x as usize]=g.a;
g.cycles+=4+u64::from((13056&255)+g.x as usize>255);g.a=g.nz(g.state[13056+g.x as usize]);
g.cycles+=5;g.state[3072+g.x as usize]=g.a;
g.cycles+=4+u64::from((13312&255)+g.x as usize>255);g.a=g.nz(g.state[13312+g.x as usize]);
g.cycles+=5;g.state[3328+g.x as usize]=g.a;
g.cycles+=4+u64::from((13568&255)+g.x as usize>255);g.a=g.nz(g.state[13568+g.x as usize]);
g.cycles+=5;g.state[3584+g.x as usize]=g.a;
g.cycles+=4+u64::from((13824&255)+g.x as usize>255);g.a=g.nz(g.state[13824+g.x as usize]);
g.cycles+=5;g.state[3840+g.x as usize]=g.a;
g.cycles+=4+u64::from((14080&255)+g.x as usize>255);g.a=g.nz(g.state[14080+g.x as usize]);
g.cycles+=5;g.state[4096+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=2;return 0x2ae2;}
0x2b15},
0x2b15=>{
g.cycles+=2;g.a=g.nz(22);
g.cycles+=6;g.call(11033);return 0xffee;
},
0x2b1a=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=6;g.call(11038);return 0xffee;
},
0x2b1f=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(11043);return 0xffee;
},
0x2b24=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(11048);return 0xffee;
},
0x2b29=>{
g.cycles+=2;g.a=g.nz(157);
g.cycles+=3;g.state[101]=g.a;
g.cycles+=2;g.a=g.nz(190);
g.cycles+=3;g.state[100]=g.a;
g.cycles+=2;g.a=g.nz(158);
g.cycles+=3;g.state[99]=g.a;
g.cycles+=2;g.a=g.nz(153);
g.cycles+=3;g.state[98]=g.a;
g.cycles+=2;g.a=g.nz(152);
g.cycles+=3;g.state[97]=g.a;
g.cycles+=6;g.call(11071);return 0x2796;
},
0x2b40=>{
g.cycles+=2;g.x=g.nz(209);
g.cycles+=2;g.y=g.nz(47);
g.cycles+=2;g.a=g.nz(8);
g.cycles+=6;g.call(11080);return 0xfff1;
},
0x2b49=>{
g.cycles+=2;g.x=g.nz(223);
g.cycles+=2;g.y=g.nz(47);
g.cycles+=2;g.a=g.nz(8);
g.cycles+=6;g.call(11089);return 0xfff1;
},
0x2b52=>{
g.cycles+=2;g.x=g.nz(237);
g.cycles+=2;g.y=g.nz(47);
g.cycles+=2;g.a=g.nz(8);
g.cycles+=6;g.call(11098);return 0xfff1;
},
0x2b5b=>{
g.cycles+=2;g.x=g.nz(15);
g.cycles+=3;g.state[136]=g.x;
0x2b5f},
0x2b5f=>{
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=4;g.state[11128]=g.x;
g.cycles+=4+u64::from((11133&255)+g.x as usize>255);g.a=g.nz(g.state[11133+g.x as usize]);
g.cycles+=4;g.state[11129]=g.a;
g.cycles+=2;g.x=g.nz(118);
g.cycles+=2;g.y=g.nz(43);
g.cycles+=6;g.call(11120);return 0x1a26;
},
0x2b71=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2b5f;}
g.cycles+=6;return g.resume();
},
0x2b8d=>{
g.cycles+=2;g.x=g.nz(68);
g.cycles+=2;g.y=g.nz(44);
g.cycles+=6;g.call(11155);return 0x1a26;
},
0x2b94=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[139]=g.a;
g.cycles+=2;g.a=g.nz(100);
g.cycles+=3;g.state[140]=g.a;
0x2b9c},
0x2b9c=>{
g.cycles+=2;g.x=g.nz(207);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(11172);return 0xfff4;
},
0x2ba5=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2bae;}
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;return 0x2bf1;
},
0x2bae=>{
g.cycles+=2;g.x=g.nz(206);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(11190);return 0xfff4;
},
0x2bb7=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2bc0;}
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;return 0x2bf1;
},
0x2bc0=>{
g.cycles+=2;g.x=g.nz(238);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(11208);return 0xfff4;
},
0x2bc9=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2bd2;}
g.cycles+=2;g.a=g.nz(3);
g.cycles+=3;return 0x2bf1;
},
0x2bd2=>{
g.cycles+=2;g.x=g.nz(237);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=2;g.a=g.nz(129);
g.cycles+=6;g.call(11226);return 0xfff4;
},
0x2bdb=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2be4;}
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;return 0x2bf1;
},
0x2be4=>{
g.cycles+=5;g.state[139]=g.nz(g.state[139].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2b9c;}
g.cycles+=5;g.state[140]=g.nz(g.state[140].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2b9c;}
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=3;return 0x29ae;
},
0x2bf1=>{
g.cycles+=3;g.state[94]=g.a;
g.cycles+=3;g.state[95]=g.a;
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(48);
g.cycles+=6;g.call(11258);return 0xffee;
},
0x2bfb=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(11263);return 0x2c5e;
},
0x2c00=>{
g.cycles+=2;g.x=g.nz(3);
0x2c02},
0x2c02=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=4;g.state[(36u8.wrapping_add(g.x)) as usize]=g.a;
g.cycles+=2;g.a=g.nz(5);
g.cycles+=4;g.state[(32u8.wrapping_add(g.x)) as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2c02;}
g.cycles+=2;g.x=g.nz(3);
g.cycles+=3;g.state[136]=g.x;
0x2c11},
0x2c11=>{
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.y=g.nz(7);
g.cycles+=2;g.a=g.nz(0);
0x2c1d},
0x2c1d=>{
g.cycles+=5;g.state[1280+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2c1d;}
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_sub(1));
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2c11;}
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[80]=g.a;
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;g.state[93]=g.a;
0x2c32},
0x2c32=>{
g.cycles+=5;g.state[93]=g.nz(g.state[93].wrapping_sub(1));
g.cycles+=6;g.call(11318);return 0x2e08;
},
0x2c37=>{
g.cycles+=3;g.a=g.nz(g.state[93]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2c32;}
g.cycles+=6;g.call(11325);return 0x2e37;
},
0x2c3e=>{
g.cycles+=2;g.a=g.nz(26);
g.cycles+=6;g.call(11330);return 0xffee;
},
0x2c43=>{
g.cycles+=6;return g.resume();
},
0x2c5e=>{
g.cycles+=3;g.state[138]=g.a;
0x2c60},
0x2c60=>{
g.cycles+=2;g.y=g.nz(0);
g.cycles+=2;g.x=g.nz(0);
0x2c64},
0x2c64=>{
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2c64;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2c64;}
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2c60;}
g.cycles+=6;return g.resume();
},
0x2c6f=>{
g.cycles+=2;g.x=g.nz(g.sp);
g.cycles+=3;g.state[27]=g.x;
g.cycles+=6;g.call(11380);return 0x2cd8;
},
0x2c75=>{
g.cycles+=2;g.a=g.nz(16);
g.cycles+=6;g.call(11385);return 0xffee;
},
0x2c7a=>{
g.cycles+=6;g.call(11388);return 0x2ce5;
},
0x2c7d=>{
g.cycles+=6;g.call(11391);return 0x2838;
},
0x2c80=>{
g.cycles+=6;g.call(11394);return 0x2d44;
},
0x2c83=>{
g.cycles+=2;g.a=g.nz(30);
g.cycles+=3;g.state[138]=g.a;
0x2c87},
0x2c87=>{
g.cycles+=6;g.call(11401);return 0x2db0;
},
0x2c8a=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2c87;}
g.cycles+=6;g.call(11408);return 0x2cc6;
},
0x2c91=>{
g.cycles+=2;g.a=g.nz(20);
g.cycles+=3;g.state[138]=g.a;
0x2c95},
0x2c95=>{
g.cycles+=6;g.call(11415);return 0x2db0;
},
0x2c98=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2c95;}
g.cycles+=2;g.a=g.nz(16);
g.cycles+=6;g.call(11424);return 0xffee;
},
0x2ca1=>{
g.cycles+=6;g.call(11427);return 0x2ce5;
},
0x2ca4=>{
g.cycles+=6;g.call(11430);return 0x900;
},
0x2ca7=>{
g.cycles+=6;g.call(11433);return 0x2d44;
},
0x2caa=>{
g.cycles+=2;g.a=g.nz(30);
g.cycles+=3;g.state[138]=g.a;
0x2cae},
0x2cae=>{
g.cycles+=6;g.call(11440);return 0x2db0;
},
0x2cb1=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2cae;}
g.cycles+=6;g.call(11447);return 0x2cc6;
},
0x2cb8=>{
g.cycles+=2;g.a=g.nz(20);
g.cycles+=3;g.state[138]=g.a;
0x2cbc},
0x2cbc=>{
g.cycles+=6;g.call(11454);return 0x2db0;
},
0x2cbf=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2cbc;}
g.cycles+=3;return 0x2c75;
},
0x2cc6=>{
g.cycles+=6;g.call(11464);return 0x1aa4;
},
0x2cc9=>{
g.cycles+=3;g.a=g.nz(g.state[102]);
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=3;g.state[80]=g.a;
g.cycles+=3;g.state[92]=g.a;
g.cycles+=6;g.call(11475);return 0x1b33;
},
0x2cd4=>{
g.cycles+=6;g.call(11478);return 0x2e9c;
},
0x2cd7=>{
g.cycles+=6;return g.resume();
},
0x2cd8=>{
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;g.state[94]=g.a;
g.cycles+=3;g.state[95]=g.a;
g.cycles+=6;g.call(11488);return 0x2c00;
},
0x2ce1=>{
g.cycles+=6;g.call(11491);return 0x2dca;
},
0x2ce4=>{
g.cycles+=6;return g.resume();
},
0x2ce5=>{
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.a=g.nz(48);
g.cycles+=2;g.x=g.nz(2);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11505);return 0x2dbe;
},
0x2cf2=>{
g.cycles+=2;g.a=g.nz(49);
g.cycles+=2;g.x=g.nz(17);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11514);return 0x2dbe;
},
0x2cfb=>{
g.cycles+=2;g.a=g.nz(50);
g.cycles+=2;g.x=g.nz(32);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11523);return 0x2dbe;
},
0x2d04=>{
g.cycles+=2;g.a=g.nz(48);
g.cycles+=2;g.x=g.nz(47);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11532);return 0x2dbe;
},
0x2d0d=>{
g.cycles+=2;g.a=g.nz(51);
g.cycles+=2;g.x=g.nz(62);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11541);return 0x2dbe;
},
0x2d16=>{
g.cycles+=2;g.a=g.nz(52);
g.cycles+=2;g.x=g.nz(77);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11550);return 0x2dbe;
},
0x2d1f=>{
g.cycles+=2;g.a=g.nz(53);
g.cycles+=2;g.x=g.nz(92);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11559);return 0x2dbe;
},
0x2d28=>{
g.cycles+=2;g.a=g.nz(53);
g.cycles+=2;g.x=g.nz(114);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11568);return 0x2dbe;
},
0x2d31=>{
g.cycles+=2;g.a=g.nz(54);
g.cycles+=2;g.x=g.nz(129);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11577);return 0x2dbe;
},
0x2d3a=>{
g.cycles+=2;g.a=g.nz(54);
g.cycles+=2;g.x=g.nz(144);
g.cycles+=2;g.y=g.nz(240);
g.cycles+=6;g.call(11586);return 0x2dbe;
},
0x2d43=>{
g.cycles+=6;return g.resume();
},
0x2d44=>{
g.cycles+=2;g.x=g.nz(76);
g.cycles+=2;g.y=g.nz(45);
g.cycles+=6;g.call(11594);return 0x1a26;
},
0x2d4b=>{
g.cycles+=6;return g.resume();
},
0x2d88=>{
g.cycles+=2;g.a=g.nz(129);
g.cycles+=2;g.x=g.nz(174);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=6;g.call(11664);return 0xfff4;
},
0x2d91=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2d99;}
g.cycles+=3;g.x=g.nz(g.state[27]);
g.cycles+=2;g.sp=g.x;
g.cycles+=6;return g.resume();
},
0x2d99=>{
g.cycles+=2;g.a=g.nz(129);
g.cycles+=2;g.x=g.nz(185);
g.cycles+=2;g.y=g.nz(255);
g.cycles+=6;g.call(11681);return 0xfff4;
},
0x2da2=>{
g.cycles+=2;g.compare(g.y,0);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2da7;}
g.cycles+=6;return g.resume();
},
0x2da7=>{
g.cycles+=3;g.x=g.nz(g.state[27]);
g.cycles+=2;g.sp=g.x;
g.cycles+=6;g.call(11692);return 0x903;
},
0x2dad=>{
g.cycles+=3;return 0x2c75;
},
0x2db0=>{
g.cycles+=6;g.call(11698);return 0x2d88;
},
0x2db3=>{
g.cycles+=2;g.x=g.nz(0);
g.cycles+=2;g.y=g.nz(0);
0x2db7},
0x2db7=>{
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2db7;}
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2db7;}
g.cycles+=6;return g.resume();
},
0x2dbe=>{
g.cycles+=3;g.push(g.a);
g.cycles+=6;g.call(11713);return 0x1987;
},
0x2dc2=>{
g.cycles+=4;let b=g.pop();g.a=g.nz(b);
g.cycles+=6;g.call(11717);return 0x19db;
},
0x2dc6=>{
g.cycles+=6;g.call(11720);return 0x1902;
},
0x2dc9=>{
g.cycles+=6;return g.resume();
},
0x2dca=>{
g.cycles+=3;g.a=g.nz(g.state[80]);
g.cycles+=2;g.a=g.nz(g.a&7);
g.cycles+=3;g.state[92]=g.a;
g.cycles+=3;g.a=g.nz(g.state[80]);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=2;g.a=g.shift(g.a,true,false);
g.cycles+=3;g.state[77]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[53]=g.a;
g.cycles+=3;g.a=g.nz(g.state[77]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2de1;}
g.cycles+=5;g.state[53]=g.nz(g.state[53].wrapping_add(1));
0x2de1},
0x2de1=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[56]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[54]=g.a;
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.x=g.nz(g.state[77]);
g.cycles+=2;g.compare(g.x,4);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2df3;}
g.cycles+=2;g.a=g.nz(5);
0x2df3},
0x2df3=>{
g.cycles+=3;g.state[55]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[62]=g.a;
g.cycles+=3;g.state[79]=g.a;
g.cycles+=3;g.state[28]=g.a;
g.cycles+=2;g.a=g.nz(118);
g.cycles+=3;g.state[102]=g.a;
g.cycles+=3;g.state[103]=g.a;
g.cycles+=3;g.state[104]=g.a;
g.cycles+=3;g.state[105]=g.a;
g.cycles+=6;return g.resume();
},
0x2e08=>{
g.cycles+=3;g.a=g.nz(g.state[93]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=3;g.a=g.nz(g.state[80]);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(1);
g.cycles+=2;g.compare(g.a,10);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2e1c;}
g.cycles+=2;g.a=g.nz(9);
0x2e1c},
0x2e1c=>{
g.cycles+=5;g.state[1288+g.x as usize]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=5;g.state[1289+g.x as usize]=g.a;
g.cycles+=5;g.state[1290+g.x as usize]=g.a;
g.cycles+=5;g.state[1291+g.x as usize]=g.a;
g.cycles+=2;g.y=g.nz(16);
0x2e2c},
0x2e2c=>{
g.cycles+=5;g.state[1296+g.x as usize]=g.a;
g.cycles+=5;g.state[1312+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2e2c;}
g.cycles+=6;return g.resume();
},
0x2e37=>{
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=4;g.a=g.nz(g.state[(36u8.wrapping_add(g.x)) as usize]);
g.cycles+=3;g.state[80]=g.a;
g.cycles+=2;g.a=g.nz(g.x);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.state[78]=g.a;
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.y=g.nz(0);
0x2e49},
0x2e49=>{
g.cycles+=4+u64::from((1280&255)+g.x as usize>255);g.a=g.nz(g.state[1280+g.x as usize]);
g.cycles+=5;g.state[40+g.y as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2e49;}
g.cycles+=3;g.x=g.nz(g.state[78]);
g.cycles+=2;g.y=g.nz(0);
0x2e59},
0x2e59=>{
g.cycles+=4+u64::from((1288&255)+g.x as usize>255);g.a=g.nz(g.state[1288+g.x as usize]);
g.cycles+=5;g.state[58+g.y as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,4);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2e59;}
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=2;g.a=g.nz(0);
g.cycles+=2;g.c=false;
0x2e6a},
0x2e6a=>{
g.cycles+=2;g.add(34);
g.cycles+=2;g.x=g.nz(g.x.wrapping_sub(1));
g.cycles+=2;if !g.n {g.cycles+=1;return 0x2e6a;}
g.cycles+=2;g.c=true;
g.cycles+=2;g.add(!21);
g.cycles+=3;g.state[63]=g.a;
g.cycles+=6;return g.resume();
},
0x2e75=>{
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=3;g.a=g.nz(g.state[80]);
g.cycles+=4;g.state[(36u8.wrapping_add(g.x)) as usize]=g.a;
g.cycles+=3;g.x=g.nz(g.state[78]);
g.cycles+=2;g.y=g.nz(0);
0x2e7f},
0x2e7f=>{
g.cycles+=4+u64::from((40&255)+g.y as usize>255);g.a=g.nz(g.state[40+g.y as usize]);
g.cycles+=5;g.state[1280+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,8);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2e7f;}
g.cycles+=3;g.x=g.nz(g.state[78]);
g.cycles+=2;g.y=g.nz(0);
0x2e8f},
0x2e8f=>{
g.cycles+=4+u64::from((58&255)+g.y as usize>255);g.a=g.nz(g.state[58+g.y as usize]);
g.cycles+=5;g.state[1288+g.x as usize]=g.a;
g.cycles+=2;g.x=g.nz(g.x.wrapping_add(1));
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=2;g.compare(g.y,4);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2e8f;}
g.cycles+=6;return g.resume();
},
0x2e9c=>{
g.cycles+=3;g.a=g.nz(g.state[85]);
g.cycles+=2;if g.z {g.cycles+=1;return 0x2ece;}
g.cycles+=2;g.a=g.nz(8);
g.cycles+=3;g.state[89]=g.a;
g.cycles+=2;g.a=g.nz(90);
g.cycles+=3;g.state[90]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[91]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(11956);return 0x19db;
},
0x2eb5=>{
g.cycles+=3;g.x=g.nz(g.state[88]);
g.cycles+=3;g.y=g.nz(g.state[89]);
g.cycles+=6;g.call(11963);return 0x1987;
},
0x2ebc=>{
g.cycles+=6;g.call(11966);return 0x1902;
},
0x2ebf=>{
g.cycles+=2;g.a=g.nz(5);
g.cycles+=6;g.call(11971);return 0x19db;
},
0x2ec4=>{
g.cycles+=3;g.x=g.nz(g.state[88]);
g.cycles+=3;g.y=g.nz(g.state[90]);
g.cycles+=6;g.call(11978);return 0x1987;
},
0x2ecb=>{
g.cycles+=6;g.call(11981);return 0x1902;
},
0x2ece=>{
g.cycles+=2;g.a=g.nz(4);
g.cycles+=3;g.state[48]=g.a;
g.cycles+=2;g.a=g.nz(204);
g.cycles+=3;g.state[49]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[50]=g.a;
g.cycles+=3;g.state[51]=g.a;
g.cycles+=3;g.state[52]=g.a;
g.cycles+=6;g.call(12000);return 0x2336;
},
0x2ee1=>{
g.cycles+=2;g.x=g.nz(255);
g.cycles+=3;g.state[136]=g.x;
g.cycles+=3;g.a=g.nz(g.state[77]);
g.cycles+=2;g.compare(g.a,1);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2eef;}
g.cycles+=2;g.x=g.nz(0);
g.cycles+=3;g.state[87]=g.x;
0x2eef},
0x2eef=>{
g.cycles+=2;g.compare(g.a,3);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2ef7;}
g.cycles+=2;g.x=g.nz(5);
g.cycles+=3;g.state[87]=g.x;
0x2ef7},
0x2ef7=>{
g.cycles+=5;g.state[136]=g.nz(g.state[136].wrapping_add(1));
g.cycles+=3;g.x=g.nz(g.state[136]);
g.cycles+=3;g.compare(g.x,g.state[87]);
g.cycles+=2;if g.c {g.cycles+=2;return 0x2f27;}
g.cycles+=4+u64::from((1034&255)+g.x as usize>255);g.a=g.nz(g.state[1034+g.x as usize]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=5;g.state[1024+g.x as usize]=g.a;
g.cycles+=4+u64::from((1039&255)+g.x as usize>255);g.a=g.nz(g.state[1039+g.x as usize]);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.c=false;
g.cycles+=2;g.add(20);
g.cycles+=5;g.state[1029+g.x as usize]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=5;g.state[1044+g.x as usize]=g.a;
g.cycles+=5;g.state[1049+g.x as usize]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=5;g.state[1054+g.x as usize]=g.a;
g.cycles+=6;g.call(12067);return 0x234b;
},
0x2f24=>{
g.cycles+=3;return 0x2ef7;
},
0x2f27=>{
g.cycles+=2;g.a=g.nz(3);
g.cycles+=6;g.call(12075);return 0x2c5e;
},
0x2f2c=>{
g.cycles+=2;g.a=g.nz(60);
g.cycles+=3;g.state[64]=g.a;
g.cycles+=2;g.a=g.nz(32);
g.cycles+=3;g.state[65]=g.a;
g.cycles+=2;g.a=g.nz(6);
g.cycles+=3;g.state[72]=g.a;
g.cycles+=6;g.call(12090);return 0x2324;
},
0x2f3b=>{
g.cycles+=2;g.a=g.nz(7);
g.cycles+=3;g.state[66]=g.a;
g.cycles+=3;g.state[68]=g.a;
g.cycles+=2;g.a=g.nz(2);
g.cycles+=3;g.state[67]=g.a;
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[69]=g.a;
g.cycles+=3;g.state[73]=g.a;
g.cycles+=2;g.a=g.nz(1);
g.cycles+=3;g.state[76]=g.a;
g.cycles+=6;g.call(12113);return 0x2f64;
},
0x2f52=>{
g.cycles+=6;return g.resume();
},
0x2f53=>{
g.cycles+=3;g.a=g.nz(g.state[62]);
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2f58;}
g.cycles+=6;return g.resume();
},
0x2f58=>{
g.cycles+=2;g.a=g.nz(0);
g.cycles+=3;g.state[62]=g.a;
g.cycles+=6;g.call(12126);return 0x2f64;
},
0x2f5f=>{
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=6;g.state[(32u8.wrapping_add(g.x)) as usize]=g.nz(g.state[(32u8.wrapping_add(g.x)) as usize].wrapping_add(1));
g.cycles+=6;return g.resume();
},
0x2f64=>{
g.cycles+=2;g.a=g.nz(32);
g.cycles+=3;g.state[127]=g.a;
g.cycles+=3;g.x=g.nz(g.state[93]);
g.cycles+=4;g.a=g.nz(g.state[(32u8.wrapping_add(g.x)) as usize]);
g.cycles+=2;g.compare(g.a,9);
g.cycles+=2;if !g.c {g.cycles+=1;return 0x2f71;}
g.cycles+=6;return g.resume();
},
0x2f71=>{
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=2;g.a=g.shift(g.a,false,false);
g.cycles+=3;g.add(g.state[63]);
g.cycles+=2;g.add(10);
g.cycles+=2;g.x=g.nz(g.a);
g.cycles+=2;g.y=g.nz(238);
g.cycles+=6;g.call(12156);return 0x1987;
},
0x2f7d=>{
g.cycles+=2;g.a=g.nz(47);
g.cycles+=6;g.call(12161);return 0x19db;
},
0x2f82=>{
g.cycles+=6;g.call(12164);return 0x1902;
},
0x2f85=>{
g.cycles+=6;return g.resume();
},
0x2f86=>{
g.cycles+=3;g.state[118]=g.x;
g.cycles+=3;g.state[119]=g.y;
g.cycles+=2;g.y=g.nz(0);
g.cycles+=3;g.state[137]=g.y;
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=3;g.state[138]=g.a;
0x2f92},
0x2f92=>{
g.cycles+=3;g.y=g.nz(g.state[137]);
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=4;g.state[3236]=g.a;
g.cycles+=2;g.y=g.nz(g.y.wrapping_add(1));
g.cycles+=5+u64::from((g.ptr(118)&255)+g.y as usize>255);g.a=g.nz(g.state[g.ptr(118)+g.y as usize]);
g.cycles+=4;g.state[3238]=g.a;
g.cycles+=3;g.state[137]=g.y;
g.cycles+=2;g.x=g.nz(160);
g.cycles+=2;g.y=g.nz(12);
g.cycles+=2;g.a=g.nz(7);
g.cycles+=6;g.call(12202);return 0xfff1;
},
0x2fab=>{
g.cycles+=5;g.state[138]=g.nz(g.state[138].wrapping_sub(1));
g.cycles+=2;if !g.z {g.cycles+=1;return 0x2f92;}
g.cycles+=6;return g.resume();
},
_=>panic!("unknown continuation {block:04x}")}}