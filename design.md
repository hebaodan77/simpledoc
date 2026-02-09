### 区块级

#### 标题✅
语法:
@title[content]
@title(1..=6)[content]

例子:
@title[一个文档类标记语言]
渲染:
<h1>一个文档类标记语言</h1>

#### 代码块✅
语法:
@code(lang)
content1
content2
@

例子:
@code(python)
let a = 1;
print(a)
@
渲染:
<pre><code>
let a = 1;
print(a)
</code></pre>

#### 引用块✅
语法:
@quote
content1
content2
@

例子:
@quote
医院里的墙比教堂听过更多的祈祷
酒店里的床比监狱听过更多的谎话
学校比婚礼见证了更多真诚的表白
战士比牧师听过更多的山盟海誓
离开比遇见更能看清一个人的内心
分开比相处更能见证两个人的爱情
夏天的风比秋天的更加萧瑟
冬天的暖阳比春天更加温暖
死亡面前的爱情比婚礼面前的爱情更真诚。
@
渲染:
<blockquote>
  医院里的墙比教堂听过更多的祈祷<br>
  酒店里的床比监狱听过更多的谎话<br>
  学校比婚礼见证了更多真诚的表白<br>
  战士比牧师听过更多的山盟海誓<br>
  离开比遇见更能看清一个人的内心<br>
  分开比相处更能见证两个人的爱情<br>
  夏天的风比秋天的更加萧瑟<br>
  冬天的暖阳比春天更加温暖<br>
  死亡面前的爱情比婚礼面前的爱情更真诚。<br>
</blockquote>

#### 列表块❌(没有语义化,但能用)
语法:
@list
- content1
- content2
    - content3
    - content4
- content5
@

例子:
不是哥们,例子什么时候删了,我不想写了

渲染:
<pre>
1. 水果:
    1. 欧润橘
    2. apple
    3. bananananananana
2. 蔬菜:
    1. 胡萝卜
    2. 土豆
3. 其他
</pre>

#### 表格❌(没有语义化,但能用)
语法:
@table
content|content|content
content|content|content
content|content|content
@

例子:
@table
姓名|心理学|动力学|天文学
坤坤|91|78|2.5
小鸡子|11|45|14
@
渲染:
<pre>
姓名  |心理学|动力学|天文学
坤坤  |91    |78    |2.5   
小鸡子|11    |45    |14    
</pre>

### 分割线✅
语法:
@divider
渲染:
<hr>

### 隐式区块

#### 段落✅
语法:
content1
content2

例子:
罗马不是一天建成的,别一天把自己累成骡马
长风破浪会有时,煤炭也能变钻石
渲染:
<p>罗马不是一天建成的,别一天把自己累成骡马</p>
<p>长风破浪会有时,煤炭也能变钻石</p>

#### 元数据区块✅
语法:
@meta(key1=value1;key2=value2;key3=value3;key4=value4)

### 内联

#### 强调
1. 粗体✅
语法:
@bold[content]
例子:
@bold[这是一个例子]
渲染:
<strong>这是一个例子</strong>

2. 斜体✅
语法:
@italic[content]
例子:
@italic[这是一个例子]
渲染:
<em>这是一个例子</em>

3. 粗斜线✅
语法:
@bold;italic[content]
例子:
@bold;italic[这是一个例子]
渲染:
<strong><em>这是一个例子</em></strong>
4. 单行代码✅
语法:
@incode[content]
例子:
@incode[console.log("ccc")]
渲染:
<code>console.log("ccc")</code>
5. 删除线✅
语法:
@del[content]
例子:
@del[例子]
渲染:
<s>例子</s>
6. 下划线✅
语法:
@under[content]
例子:
@under[例子]
渲染:
<u>例子</u>


#### 引用
1. 链接✅
语法:
@link(url)[alternative text]
例子:
@link(http://xxx.xxx.xxx.xxx:xxx/)[好看的]
渲染:
<a href="http://xxx.xxx.xxx.xxx:xxx/">好看的</a>

2. 图片✅
语法:
@img(url)[alternative text]
例子:
@img(image.jpg)[好看的]
渲染:
<img src="image.jpg" alt="好看的">

### 特殊

#### 转义✅
语法:
@content
例子:
@[和@]
渲染:
[和]

#### 颜色
1. 文本✅
语法:
@color(color)[content]
例子:
@color(red)[这是红色]
渲染:
<span style="color: red">这是红色</span>
2. 背景✅
语法:
@background(color)[content]
3. 组合✅
语法:
@color(color);background(color)[content]

### 扩展✅

#### 警告
语法:
@quote(warning)
content1
content2
@

#### 疑问
语法:
@quote(question)
content1
content2
@

#### 提示
语法:
@quote(tip)
content1
content2
@

#### 区块对齐✅
语法:
@align(Alignment)
Alignment∈{"left","center","right","justify"}

### 复合内联✅
这是@italic[一个@bold[重要]的文本],@del[真的很重要]

渲染:
这是<em>一个<strong>重要</strong>的文本</em>,<del>真的很重要</del>

### 同级内联✅
这是@bold;color(blue)[复合]的标注