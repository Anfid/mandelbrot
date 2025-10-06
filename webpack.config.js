const path = require("path");
const HtmlWebpackPlugin = require("html-webpack-plugin");
const WasmPackPlugin = require("@wasm-tool/wasm-pack-plugin");

const dist = path.resolve(__dirname, "dist");

module.exports = {
	mode: "development",
	entry: {
		index: "./js/index.tsx",
	},
	output: {
		path: dist,
		filename: "[name].js",
		chunkFilename: "[name].chunk.js",
	},
	devServer: {
		static: {
			directory: path.resolve(__dirname, "dist")
		}
	},
	resolve: {
		// Add `.ts` and `.tsx` as a resolvable extension.
		extensions: [".ts", ".tsx", ".js"],
	},
	module: {
		rules: [
			// all files with a `.ts` or `.tsx` extension will be handled by `ts-loader`
			{ test: /\.tsx?$/, loader: "ts-loader" },
			{ test: /\.html?$/, loader: "html-loader" },
		],
	},
	plugins: [
		new HtmlWebpackPlugin({
			template: "./static/index.html",
			filename: "./index.html"
		}),

		new WasmPackPlugin({
			crateDirectory: __dirname,
			forceMode: "development",
		}),
	],
	experiments: {
		asyncWebAssembly: true,
	}
};
