function generate_nonce(_r) {
	const array = new Uint8Array(18);
	crypto.getRandomValues(array);

	// Convert bytes to binary string
	const binaryString = String.fromCharCode.apply(null, array);

	// Base64 encode and make URL-safe (replace '+', '/', and remove '=')
	return btoa(binaryString)
		.replace(/\+/g, "-")
		.replace(/\//g, "_")
		.replace(/=+$/g, "");
}

export default { generate_nonce };
