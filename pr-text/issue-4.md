Title: STEP import: a part that only serves as a template comes in as an extra body at the origin

### What happened

Some STEP files describe a repeated part once, as a template, and place copies of it with mapped items. The template itself is a product of its own, but nothing places it.

- A flat file (no assembly structure) is imported correctly: only the copies come in.
- The same row of copies inside an assembly also brings in the template, as an extra body at the origin, in a component of its own.

The extra body adds to the mass and the parts list, shows up in interference checks and has to be found and deleted by hand.

### Steps to reproduce

1. Save the file below as `issue-4-assembly.step`. It holds the part "cube" (10 mm), the part "row" with three mapped copies of it at x = 0, 30 and 60 mm (y = 20 mm), and the assembly "machine", which places "row" once. Nothing places "cube".
2. Insert it with **Insert STEP**, or run the JSON below with `solidcraft-cli run file.json --results`.

```json
[
 {"command":"file.insert_step","params":{"path":"issue-4-assembly.step"}},
 {"command":"select.all","params":{}},
 {"command":"selection.get","params":{}}
]
```

Seen: four bodies. "Cube" stands at the origin in a component "cube" beside "machine". "Cube (2)" to "Cube (4)" are the three real ones.

Expected: three bodies, as for the same row in a file without the assembly.

A part that nothing places and that is no template either (no mapped item uses it) should still come in, so that no geometry gets lost.

### SolidCraft version and OS

0.73.0 (release build, `7d8c105d`), Linux x86_64. The file was written by hand for this report.

### Screenshots

`bilder/4-step-template-before-1280x720.png`

<details><summary>issue-4-assembly.step</summary>

```
ISO-10303-21;
HEADER;
FILE_DESCRIPTION((''),'2;1');
FILE_NAME('t','',(''),(''),'','hand','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));
ENDSEC;
DATA;
#200=CARTESIAN_POINT('',(0.,0.,0.));
#210=VERTEX_POINT('',#200);
#201=CARTESIAN_POINT('',(10.,0.,0.));
#211=VERTEX_POINT('',#201);
#202=CARTESIAN_POINT('',(10.,10.,0.));
#212=VERTEX_POINT('',#202);
#203=CARTESIAN_POINT('',(0.,10.,0.));
#213=VERTEX_POINT('',#203);
#204=CARTESIAN_POINT('',(0.,0.,10.));
#214=VERTEX_POINT('',#204);
#205=CARTESIAN_POINT('',(10.,0.,10.));
#215=VERTEX_POINT('',#205);
#206=CARTESIAN_POINT('',(10.,10.,10.));
#216=VERTEX_POINT('',#206);
#207=CARTESIAN_POINT('',(0.,10.,10.));
#217=VERTEX_POINT('',#207);
#340=DIRECTION('',(1.,0.,0.));
#341=VECTOR('',#340,1.);
#300=LINE('',#200,#341);
#320=EDGE_CURVE('',#210,#211,#300,.T.);
#342=DIRECTION('',(0.,1.,0.));
#343=VECTOR('',#342,1.);
#301=LINE('',#201,#343);
#321=EDGE_CURVE('',#211,#212,#301,.T.);
#344=DIRECTION('',(-1.,0.,0.));
#345=VECTOR('',#344,1.);
#302=LINE('',#202,#345);
#322=EDGE_CURVE('',#212,#213,#302,.T.);
#346=DIRECTION('',(0.,-1.,0.));
#347=VECTOR('',#346,1.);
#303=LINE('',#203,#347);
#323=EDGE_CURVE('',#213,#210,#303,.T.);
#348=DIRECTION('',(1.,0.,0.));
#349=VECTOR('',#348,1.);
#304=LINE('',#204,#349);
#324=EDGE_CURVE('',#214,#215,#304,.T.);
#350=DIRECTION('',(0.,1.,0.));
#351=VECTOR('',#350,1.);
#305=LINE('',#205,#351);
#325=EDGE_CURVE('',#215,#216,#305,.T.);
#352=DIRECTION('',(-1.,0.,0.));
#353=VECTOR('',#352,1.);
#306=LINE('',#206,#353);
#326=EDGE_CURVE('',#216,#217,#306,.T.);
#354=DIRECTION('',(0.,-1.,0.));
#355=VECTOR('',#354,1.);
#307=LINE('',#207,#355);
#327=EDGE_CURVE('',#217,#214,#307,.T.);
#356=DIRECTION('',(0.,0.,1.));
#357=VECTOR('',#356,1.);
#308=LINE('',#200,#357);
#328=EDGE_CURVE('',#210,#214,#308,.T.);
#358=DIRECTION('',(0.,0.,1.));
#359=VECTOR('',#358,1.);
#309=LINE('',#201,#359);
#329=EDGE_CURVE('',#211,#215,#309,.T.);
#360=DIRECTION('',(0.,0.,1.));
#361=VECTOR('',#360,1.);
#310=LINE('',#202,#361);
#330=EDGE_CURVE('',#212,#216,#310,.T.);
#362=DIRECTION('',(0.,0.,1.));
#363=VECTOR('',#362,1.);
#311=LINE('',#203,#363);
#331=EDGE_CURVE('',#213,#217,#311,.T.);
#400=ORIENTED_EDGE('',*,*,#323,.F.);
#401=ORIENTED_EDGE('',*,*,#322,.F.);
#402=ORIENTED_EDGE('',*,*,#321,.F.);
#403=ORIENTED_EDGE('',*,*,#320,.F.);
#405=EDGE_LOOP('',(#400,#401,#402,#403));
#406=FACE_OUTER_BOUND('',#405,.T.);
#407=CARTESIAN_POINT('',(0.,0.,0.));
#408=DIRECTION('',(0.,0.,-1.));
#409=AXIS2_PLACEMENT_3D('',#407,#408,$);
#410=PLANE('',#409);
#411=ADVANCED_FACE('',(#406),#410,.T.);
#420=ORIENTED_EDGE('',*,*,#324,.T.);
#421=ORIENTED_EDGE('',*,*,#325,.T.);
#422=ORIENTED_EDGE('',*,*,#326,.T.);
#423=ORIENTED_EDGE('',*,*,#327,.T.);
#425=EDGE_LOOP('',(#420,#421,#422,#423));
#426=FACE_OUTER_BOUND('',#425,.T.);
#427=CARTESIAN_POINT('',(0.,0.,10.));
#428=DIRECTION('',(0.,0.,1.));
#429=AXIS2_PLACEMENT_3D('',#427,#428,$);
#430=PLANE('',#429);
#431=ADVANCED_FACE('',(#426),#430,.T.);
#440=ORIENTED_EDGE('',*,*,#320,.T.);
#441=ORIENTED_EDGE('',*,*,#329,.T.);
#442=ORIENTED_EDGE('',*,*,#324,.F.);
#443=ORIENTED_EDGE('',*,*,#328,.F.);
#445=EDGE_LOOP('',(#440,#441,#442,#443));
#446=FACE_OUTER_BOUND('',#445,.T.);
#447=CARTESIAN_POINT('',(0.,0.,0.));
#448=DIRECTION('',(0.,-1.,0.));
#449=AXIS2_PLACEMENT_3D('',#447,#448,$);
#450=PLANE('',#449);
#451=ADVANCED_FACE('',(#446),#450,.T.);
#460=ORIENTED_EDGE('',*,*,#321,.T.);
#461=ORIENTED_EDGE('',*,*,#330,.T.);
#462=ORIENTED_EDGE('',*,*,#325,.F.);
#463=ORIENTED_EDGE('',*,*,#329,.F.);
#465=EDGE_LOOP('',(#460,#461,#462,#463));
#466=FACE_OUTER_BOUND('',#465,.T.);
#467=CARTESIAN_POINT('',(10.,0.,0.));
#468=DIRECTION('',(1.,0.,0.));
#469=AXIS2_PLACEMENT_3D('',#467,#468,$);
#470=PLANE('',#469);
#471=ADVANCED_FACE('',(#466),#470,.T.);
#480=ORIENTED_EDGE('',*,*,#322,.T.);
#481=ORIENTED_EDGE('',*,*,#331,.T.);
#482=ORIENTED_EDGE('',*,*,#326,.F.);
#483=ORIENTED_EDGE('',*,*,#330,.F.);
#485=EDGE_LOOP('',(#480,#481,#482,#483));
#486=FACE_OUTER_BOUND('',#485,.T.);
#487=CARTESIAN_POINT('',(10.,10.,0.));
#488=DIRECTION('',(0.,1.,0.));
#489=AXIS2_PLACEMENT_3D('',#487,#488,$);
#490=PLANE('',#489);
#491=ADVANCED_FACE('',(#486),#490,.T.);
#500=ORIENTED_EDGE('',*,*,#323,.T.);
#501=ORIENTED_EDGE('',*,*,#328,.T.);
#502=ORIENTED_EDGE('',*,*,#327,.F.);
#503=ORIENTED_EDGE('',*,*,#331,.F.);
#505=EDGE_LOOP('',(#500,#501,#502,#503));
#506=FACE_OUTER_BOUND('',#505,.T.);
#507=CARTESIAN_POINT('',(0.,10.,0.));
#508=DIRECTION('',(-1.,0.,0.));
#509=AXIS2_PLACEMENT_3D('',#507,#508,$);
#510=PLANE('',#509);
#511=ADVANCED_FACE('',(#506),#510,.T.);
#100=CLOSED_SHELL('',(#411,#431,#451,#471,#491,#511));
#101=MANIFOLD_SOLID_BREP('Cube',#100);
#90=(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#88))GLOBAL_UNIT_ASSIGNED_CONTEXT((#89,#98))REPRESENTATION_CONTEXT('',''));
#88=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-6),#89,'','');
#89=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));
#98=(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.));
#4001=CARTESIAN_POINT('',(0.,0.,0.));
#4000=AXIS2_PLACEMENT_3D('',#4001,$,$);
#60=ADVANCED_BREP_SHAPE_REPRESENTATION('cube',(#101,#4000),#90);
#80=PRODUCT_CONTEXT('',#81,'mechanical');
#81=APPLICATION_CONTEXT('x');
#82=PRODUCT_DEFINITION_CONTEXT('part definition',#81,'design');
#5000=CARTESIAN_POINT('',(0.,20.,0.));
#5001=AXIS2_PLACEMENT_3D('',#5000,$,$);
#5002=REPRESENTATION_MAP(#4000,#60);
#5003=MAPPED_ITEM('',#5002,#5001);
#5010=CARTESIAN_POINT('',(30.,20.,0.));
#5011=AXIS2_PLACEMENT_3D('',#5010,$,$);
#5012=REPRESENTATION_MAP(#4000,#60);
#5013=MAPPED_ITEM('',#5012,#5011);
#5020=CARTESIAN_POINT('',(60.,20.,0.));
#5021=AXIS2_PLACEMENT_3D('',#5020,$,$);
#5022=REPRESENTATION_MAP(#4000,#60);
#5023=MAPPED_ITEM('',#5022,#5021);
#70=SHAPE_REPRESENTATION('row',(#5003,#5013,#5023,#4000),#90);
#600=PRODUCT('cube','cube','',(#80));
#601=PRODUCT_DEFINITION_FORMATION('','',#600);
#602=PRODUCT_DEFINITION('design','',#601,#82);
#603=PRODUCT_DEFINITION_SHAPE('','',#602);
#604=SHAPE_DEFINITION_REPRESENTATION(#603,#60);
#610=PRODUCT('row','row','',(#80));
#611=PRODUCT_DEFINITION_FORMATION('','',#610);
#612=PRODUCT_DEFINITION('design','',#611,#82);
#613=PRODUCT_DEFINITION_SHAPE('','',#612);
#614=SHAPE_DEFINITION_REPRESENTATION(#613,#70);
#71=SHAPE_REPRESENTATION('machine',(#4000),#90);
#620=PRODUCT('machine','machine','',(#80));
#621=PRODUCT_DEFINITION_FORMATION('','',#620);
#622=PRODUCT_DEFINITION('design','',#621,#82);
#623=PRODUCT_DEFINITION_SHAPE('','',#622);
#624=SHAPE_DEFINITION_REPRESENTATION(#623,#71);
#630=NEXT_ASSEMBLY_USAGE_OCCURRENCE('630','row:1','',#622,#612,$);
ENDSEC;
END-ISO-10303-21;
```

</details>
