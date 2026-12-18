
# Check if the user provided a compound name
if [ "$#" -ne 1 ]; then
    echo "Usage: $0 <compound_name>"
    exit 1
fi

COMPOUND_NAME="$1"

# Encode the compound name for the URL
ENCODED_NAME=$(echo "$COMPOUND_NAME" | jq -sRr @uri)

# Define the PubChem API URL for searching by compound name
PUBCHEM_URL="https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/name/${ENCODED_NAME}/JSON"

# Query the PubChem API and fetch JSON data
RESPONSE=$(curl -s "$PUBCHEM_URL")

# Check if the request was successful
if [[ "$RESPONSE" == *"Error"* ]]; then
    echo "Error fetching data from PubChem: $RESPONSE"
    exit 1
fi

# Print the JSON response
echo "$RESPONSE"

How