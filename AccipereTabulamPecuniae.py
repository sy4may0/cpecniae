# Accipere Tabulam Pecuniae
# Get finance data from yahoo finance
import yfinance as yf
import argparse

# Build argment
def construere_datum():
    parser = argparse.ArgumentParser(description='Accipere Tabulam Pecuniae')
    parser.add_argument('--stock', type=str, default='VT', help='Name of the stock')
    parser.add_argument('--start', type=str, default='2008-01-01', help='Start date')
    parser.add_argument('--end', type=str, default='2026-1-1', help='End date')
    parser.add_argument('--outdir', type=str, default='stock_data', help='Output directory')

    return parser.parse_args()

def accipere_tabulam_pecuniae(stock, start, end):
    data = yf.download(stock, start=start, end=end)
    data.columns = data.columns.get_level_values(0)
    data = data.reset_index()
    return data

def servare_tabulam_pecuniae(data, outdir, stock):
    data.to_csv(f'{outdir}/{stock}.csv', index=False)

if __name__ == '__main__':
    args = construere_datum()
    data = accipere_tabulam_pecuniae(args.stock, args.start, args.end)
    servare_tabulam_pecuniae(data, args.outdir, args.stock)
