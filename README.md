# katana-render-mathjax

KatanA Render Runtimeの数式描画エンジンです。MathJaxの生成済みランタイムをV8で実行し、入力の数式をSVGへ変換します。描画契約、V8、描画ブリッジは共通クレートを利用します。

## 検証

`cargo test --locked --all-targets --all-features` で、既存の単体・結合テストを実行します。テストはSVG出力に加え、ランタイムの選択とfingerprint、入力エラー、欠落リソースの扱いを確認します。

生成済みランタイムは `src/markdown/diagram_runtime/generated/` に、採用したMathJax 4.1.3の入力とチェックサムは `vendor/mathjax/4.1.3/` にあります。
