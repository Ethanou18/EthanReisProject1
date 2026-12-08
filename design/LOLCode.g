grammar LOLCode;

lolcode
    : HAI (options {greedy=true;} : comment)*
      head? variableDefine? body KBYE EOF
    ;

comment
    : OBTW WORD+ TLDR
    ;

head
    : HEAD variableDefine? title MKAY
    ;

title
    : TITLE variableDefine? (text | variableUse)* OIC
    ;

body
    : innerBody*
    ;

innerBody
    : paragraph
    | comment
    | bold
    | list
    | link
    | newline
    | variableUse
    | text
    ;

paragraph
    : PARAGRAF variableDefine? innerParagraph MKAY
    ;

innerParagraph
    : innerText*
    ;

innerText
    : variableUse
    | comment
    | bold
    | list
    | link
    | newline
    | text
    ;

bold
    : BOLD variableDefine? (text | variableUse)* OIC
    ;

list
    : LIST listItem+ MKAY
    ;

listItem
    : ITEM variableDefine? innerList OIC
    ;

innerList
    : listContent*
    ;

listContent
    : bold
    | comment
    | link
    | newline
    | variableUse
    | text
    ;

link
    : LINX WORD OIC
    ;

newline
    : NEWLINE
    ;

variableDefine
    : IHAZ WORD ITIZ WORD+ MKAY
    ;

variableUse
    : VAR WORD OIC
    ;

text
    : WORD
    ;

HAI      : '#' H A I;
KBYE     : '#' K B Y E;
OBTW     : '#' O B T W;
TLDR     : '#' T L D R;
HEAD     : '#' M A E K GAP H E A D;
TITLE    : '#' G I M M E H GAP T I T L E;
PARAGRAF : '#' M A E K GAP P A R A G R A F;
BOLD     : '#' G I M M E H GAP B O L D;
LIST     : '#' M A E K GAP L I S T;
ITEM     : '#' G I M M E H GAP I T E M;
LINX     : '#' G I M M E H GAP L I N X;
VAR      : '#' G I M M E H GAP V A R;
NEWLINE  : '#' N E W L I N E;
IHAZ     : '#' I H A Z;
ITIZ     : '#' I T I Z;
MKAY     : '#' M K A Y;
OIC      : '#' O I C;

WORD
    : ('a'..'z' | 'A'..'Z' | '0'..'9'
      | ',' | '.' | '"' | ':' | '?'
      | '!' | '%' | '=' | '/')+
    ;

WS
    : (' ' | '\t' | '\r' | '\n')+
      {skip();}
    ;

fragment GAP : (' ' | '\t')+;

fragment A : 'a' | 'A';
fragment B : 'b' | 'B';
fragment C : 'c' | 'C';
fragment D : 'd' | 'D';
fragment E : 'e' | 'E';
fragment F : 'f' | 'F';
fragment G : 'g' | 'G';
fragment H : 'h' | 'H';
fragment I : 'i' | 'I';
fragment J : 'j' | 'J';
fragment K : 'k' | 'K';
fragment L : 'l' | 'L';
fragment M : 'm' | 'M';
fragment N : 'n' | 'N';
fragment O : 'o' | 'O';
fragment P : 'p' | 'P';
fragment Q : 'q' | 'Q';
fragment R : 'r' | 'R';
fragment S : 's' | 'S';
fragment T : 't' | 'T';
fragment U : 'u' | 'U';
fragment V : 'v' | 'V';
fragment W : 'w' | 'W';
fragment X : 'x' | 'X';
fragment Y : 'y' | 'Y';
fragment Z : 'z' | 'Z';